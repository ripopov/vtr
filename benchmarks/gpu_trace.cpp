#include "vtr_reader.h"
#include "vtr_writer.h"
#include "workload.hpp"

#include <chrono>

namespace vt = vtr;
using bench::u64;
using Clock = std::chrono::steady_clock;

namespace {
constexpr unsigned compute_units = 8;
constexpr unsigned slots = 40;
constexpr unsigned instructions_per_slot = 8500;
constexpr unsigned issue_period = 4;
constexpr unsigned sample_period = 100;
constexpr std::array metric_names{"instructions", "loads", "stores", "non_memory_instructions"};
constexpr std::array opcodes{"global_load_dword", "v_fma_f32", "v_cmp_lt_f32", "global_store_dword",
                             "v_mul_f32", "v_add_f32", "v_sub_f32", "s_cbranch_execz"};

struct Instruction {
    u64 sequence;
    vt::Address pc;
    vt::StringId label;
    u64 exec_mask;
    std::array<std::uint32_t, 32> lane_offsets;
};
} // namespace

template <> struct vt::Schema<Instruction> {
    static constexpr std::string_view name = "gpu.Instruction";
    static constexpr auto fields = std::tuple{
        vt::field("sequence", &Instruction::sequence), vt::field("pc", &Instruction::pc),
        vt::field("vtr.label", &Instruction::label), vt::field("exec_mask", &Instruction::exec_mask),
        vt::field("lane_byte_offsets", &Instruction::lane_offsets)};
};

namespace {
using StageSite = vt::Source<vt::Unit, vt::SourceKind::stage>;
struct ComputeUnit {
    std::vector<StageSite> dispatch;
    StageSite memory;
    vt::SignalId dispatch_busy, memory_busy;
    std::vector<vt::Source<Instruction, vt::SourceKind::transaction>> waves;
};

void generate(const std::string& path, unsigned rounds) {
    vt::WriterOptions options;
    options.meta.writer = "VTR GPU benchmark";
    options.meta.timescale = -9;
    options.mode = vt::ExecutionMode::inline_;
    options.encoding.compression = vt::Codec::zstd;
    vt::Writer trace(path, options);
    auto gpu = trace.scope("gpu");
    auto clock = trace.clock({.name = "clock", .parent = gpu});
    auto stats = trace.scope("stats", gpu);
    std::vector<vt::SignalId> metrics;
    for (auto name : metric_names)
        metrics.push_back(trace.signal({.name = name, .parent = stats}, {.width = 32}));
    std::vector<ComputeUnit> units;
    for (unsigned cu = 0; cu < compute_units; ++cu) {
        auto scope = trace.scope("cu" + std::to_string(cu), gpu);
        ComputeUnit unit{{},
                         trace.stages({.name = "load_store", .parent = scope}),
                         trace.signal({.name = "dispatch_busy", .parent = scope}),
                         trace.signal({.name = "load_store_busy", .parent = scope}), {}};
        for (unsigned arbiter = 0; arbiter < 4; ++arbiter)
            unit.dispatch.push_back(trace.stages({.name = "dispatch" + std::to_string(arbiter), .parent = scope}));
        for (unsigned slot = 0; slot < slots; ++slot) {
            auto wave = trace.transactions<Instruction>(
                {.name = "wave" + std::to_string(slot), .parent = scope}, "GPU_INSTRUCTION");
            trace.associate_clock(wave, clock);
            unit.waves.push_back(wave);
        }
        units.push_back(std::move(unit));
    }
    std::vector<vt::StringId> labels;
    for (auto name : opcodes) labels.push_back(trace.intern(name));
    auto execute = trace.intern("execute");
    trace.run(clock, 0, 1);
    std::array<u64, metric_names.size()> totals{};
    std::array<bool, compute_units> memory{};
    for (auto& unit : units) trace.emit(unit.memory_busy, 0);
    for (unsigned issue = 0; issue < rounds * slots; ++issue) {
        const unsigned slot = issue % slots;
        const u64 tick = issue * issue_period;
        trace.advance_time(tick);
        if (tick % sample_period == 0)
            for (unsigned m = 0; m < metrics.size(); ++m) trace.emit(metrics[m], totals[m]);
        for (unsigned cu = 0; cu < compute_units; ++cu) {
            auto& unit = units[cu];
            auto sequence = u64(issue) * compute_units + cu;
            auto bits = bench::mix(sequence);
            auto opcode = (issue / slots + slot + cu) % opcodes.size();
            bool load = opcode == 0, store = opcode == 3;
            memory[cu] = load || store;
            Instruction payload{sequence, {0x4000 + opcode * 8}, labels[opcode],
                                sequence % 5 ? UINT32_MAX : bits & UINT32_MAX,
                                {}};
            if (memory[cu]) {
                // Divergent rays access different nodes in the scene's acceleration structure.
                for (unsigned lane = 0; lane < payload.lane_offsets.size(); ++lane)
                    if ((payload.exec_mask >> lane) & 1)
                        payload.lane_offsets[lane] = bench::mix(sequence * 32 + lane) & 0xffffffc0;
            }
            auto tx = trace.begin(unit.waves[slot], payload);
            auto dispatch = trace.begin(unit.dispatch[slot % unit.dispatch.size()], tx);
            trace.end_at(dispatch, tick + 1);
            trace.embedded_stage(tx, tick + 1, execute, {}, tick + 3);
            if (memory[cu]) {
                auto visit = trace.begin_at(unit.memory, tx, tick + 1);
                trace.end_at(visit, tick + 3);
            }
            trace.end_at(tx, tick + 3, vt::Status::ok);
            trace.emit(unit.dispatch_busy, 1);
            ++totals[0];
            ++totals[load ? 1 : store ? 2 : 3];
        }
        trace.advance_time(tick + 1);
        for (unsigned cu = 0; cu < compute_units; ++cu) {
            trace.emit(units[cu].dispatch_busy, 0);
            trace.emit(units[cu].memory_busy, memory[cu]);
        }
        trace.advance_time(tick + 3);
        for (unsigned cu = 0; cu < compute_units; ++cu)
            if (memory[cu]) trace.emit(units[cu].memory_busy, 0);
    }
    trace.stop(clock, rounds * slots * issue_period);
    trace.close();
}

Clock::time_point load(const std::string& path, unsigned rounds) {
    vt::Reader reader(path, {.verify_checksums = false});
    std::vector<std::vector<vt::Record>> tracks;
    for (unsigned cu = 0; cu < compute_units; ++cu) {
        auto prefix = "gpu.cu" + std::to_string(cu) + ".";
        auto wave = reader.find_generator(prefix + "wave" + std::to_string(cu)).value();
        auto& instructions = tracks.emplace_back();
        reader.transactions({.generator = wave}, [&](const vt::Record& record) {
            if (record.stages().size() != 1 || record.end() != record.begin() + 3)
                throw std::runtime_error("incorrect wave instruction: " + prefix);
            instructions.push_back(record);
            return vt::Flow::next;
        });
        if (instructions.size() != rounds)
            throw std::runtime_error("incomplete wave track: " + prefix);
        for (auto site : {"dispatch0", "load_store"}) {
            if (site == std::string_view("load_store") && cu >= compute_units / 2) continue;
            auto generator = reader.find_generator(prefix + site).value();
            auto& stages = tracks.emplace_back();
            reader.records({.generator = generator}, [&](const vt::Record& record) {
                if (record.kind() != vt::RecordKind::stage || !record.parent())
                    throw std::runtime_error("located stage lacks instruction owner: " + prefix + site);
                stages.push_back(record);
                return vt::Flow::next;
            });
            auto expected = rounds * slots / 4;
            if (stages.size() != expected)
                throw std::runtime_error("incomplete stage track: " + prefix + site);
        }
    }
    std::vector<std::vector<std::pair<u64, u64>>> samples;
    for (unsigned m = 0; m < 3; ++m) {
        auto signal = reader.find_signal(std::string("gpu.stats.") + metric_names[m]).value();
        auto& track = samples.emplace_back();
        reader.changes(signal, {}, [&](const vt::SignalChange& change) {
            auto tick = track.size() * sample_period;
            auto expected = tick / issue_period * (m == 0 ? compute_units : 1);
            if (change.time != tick || change.value.as_u64() != expected)
                throw std::runtime_error("incorrect GPU statistic");
            track.emplace_back(change.time, change.value.as_u64());
            return vt::Flow::next;
        });
        if (track.size() != (rounds * slots * issue_period + sample_period - 1) / sample_period)
            throw std::runtime_error("incomplete GPU statistic");
    }
    return Clock::now();
}
} // namespace

double gpu_trace(const std::string& operation, const std::string& path, unsigned scale) {
    auto rounds = std::max(1u, instructions_per_slot / scale);
    auto start = Clock::now();
    if (operation == "write") {
        generate(path, rounds);
        return std::chrono::duration<double>(Clock::now() - start).count();
    }
    if (operation == "read")
        return std::chrono::duration<double>(load(path, rounds) - start).count();
    throw std::runtime_error("unknown GPU trace operation");
}
