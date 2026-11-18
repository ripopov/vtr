#include "vtr_reader.h"
#include "vtr_writer.h"
#include "workload.hpp"

#include <chrono>

namespace vt = vtr;
using bench::u64;
using Clock = std::chrono::steady_clock;

namespace {
constexpr unsigned compute_units = 8;
constexpr unsigned simds_per_cu = 4;
constexpr unsigned slots_per_simd = 8;
constexpr unsigned instructions_per_slot = 42500;
constexpr unsigned memory_ports = 2;
constexpr unsigned load_result_ready = 16;
constexpr unsigned memory_latency = 18;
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
using WaveSite = vt::Source<Instruction, vt::SourceKind::transaction>;

struct Wave {
    WaveSite site;
    unsigned issued = 0;
    u64 ready_at = 0;
};

struct Simd {
    StageSite dispatch;
    std::vector<Wave> waves;
};

struct ComputeUnit {
    StageSite memory;
    vt::SignalId dispatch_busy, memory_busy;
    std::vector<Simd> simds;
    u64 memory_busy_until = 0;
};

struct Phase {
    vt::StringId name;
    unsigned end_offset;
};

class InstructionPipeline {
  public:
    explicit InstructionPipeline(vt::Writer& trace)
        : trace_(trace),
          alu_{{{trace.intern("dispatch"), 1}, {trace.intern("operand_read"), 3},
                {trace.intern("execute"), 7}, {trace.intern("writeback"), 8}, {trace.intern("retire"), 9}}},
          memory_{{{trace.intern("dispatch"), 1}, {trace.intern("address_generation"), 2},
                   {trace.intern("coalesce"), 3}, {trace.intern("cache_lookup"), 6},
                   {trace.intern("memory_access"), 14}, {trace.intern("memory_response"), load_result_ready},
                   {trace.intern("complete"), 17}, {trace.intern("retire"), memory_latency}}} {
        for (auto name : opcodes) labels_.push_back(trace.intern(name));
    }

    void issue(WaveSite wave, StageSite dispatch, StageSite memory, unsigned opcode,
               bool uses_memory, u64 sequence, u64 tick) {
        Instruction payload{sequence, {0x4000 + opcode * 8}, labels_[opcode],
                            sequence % 5 ? UINT32_MAX : bench::mix(sequence) & UINT32_MAX, {}};
        if (uses_memory) {
            // Divergent rays access different nodes in the scene's acceleration structure.
            for (unsigned lane = 0; lane < payload.lane_offsets.size(); ++lane)
                if ((payload.exec_mask >> lane) & 1)
                    payload.lane_offsets[lane] = bench::mix(sequence * 32 + lane) & 0xffffffc0;
        }
        auto tx = trace_.begin(wave, payload);
        auto grant = trace_.begin(dispatch, tx);
        trace_.end_at(grant, tick + 1);
        if (uses_memory) {
            auto visit = trace_.begin_at(memory, tx, tick + 1);
            trace_.end_at(visit, tick + 3);
        }
        std::span<const Phase> phases = uses_memory ? std::span<const Phase>(memory_)
                                                    : std::span<const Phase>(alu_);
        auto boundary = tick;
        for (const auto& phase : phases) {
            trace_.embedded_stage(tx, boundary, phase.name, {}, tick + phase.end_offset);
            boundary = tick + phase.end_offset;
        }
        trace_.end_at(tx, boundary, vt::Status::ok);
    }

  private:
    vt::Writer& trace_;
    std::array<Phase, 5> alu_;
    std::array<Phase, 8> memory_;
    std::vector<vt::StringId> labels_;
};

using Counters = std::array<u64, metric_names.size()>;

unsigned dispatch(ComputeUnit& unit, unsigned cu, unsigned rounds, u64 tick,
                  InstructionPipeline& pipeline, Counters& totals) {
    unsigned grants = 0, memory_issues = 0;
    // Slots are in launch order. A grant never resets a wave's age.
    for (unsigned slot = 0; slot < slots_per_simd && grants != (1u << simds_per_cu) - 1; ++slot) {
        for (unsigned i = 0; i < simds_per_cu; ++i) {
            auto& simd = unit.simds[i];
            auto& wave = simd.waves[slot];
            const auto bit = 1u << i;
            if ((grants & bit) || wave.issued == rounds || wave.ready_at > tick) continue;
            const unsigned opcode = (wave.issued + slot * simds_per_cu + i + cu) % opcodes.size();
            const bool load = opcode == 0, store = opcode == 3;
            if ((load || store) && memory_issues == memory_ports) continue;

            pipeline.issue(wave.site, simd.dispatch, unit.memory, opcode, load || store, totals[0], tick);
            // A dependent load at the start of each 256-instruction block waits for its result.
            const bool dependent_load = load && wave.issued % 256 < opcodes.size();
            wave.ready_at = tick + (dependent_load ? load_result_ready : 1);
            ++wave.issued;
            ++totals[0];
            ++totals[load ? 1 : store ? 2 : 3];
            grants |= bit;
            if (load || store) ++memory_issues;
        }
    }
    if (memory_issues) unit.memory_busy_until = tick + 3;
    return grants;
}

double generate(const std::string& path, unsigned rounds) {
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
        ComputeUnit unit{trace.stages({.name = "load_store", .parent = scope}),
                         trace.signal({.name = "dispatch_busy", .parent = scope}, {.width = simds_per_cu}),
                         trace.signal({.name = "load_store_busy", .parent = scope}), {}};
        for (unsigned i = 0; i < simds_per_cu; ++i) {
            auto child = trace.scope("simd" + std::to_string(i), scope);
            Simd simd{trace.stages({.name = "dispatch", .parent = child}), {}};
            for (unsigned slot = 0; slot < slots_per_simd; ++slot) {
                auto wave = trace.transactions<Instruction>(
                    {.name = "wave" + std::to_string(slot), .parent = child}, "GPU_INSTRUCTION");
                trace.associate_clock(wave, clock);
                simd.waves.push_back({wave});
            }
            unit.simds.push_back(std::move(simd));
        }
        units.push_back(std::move(unit));
    }
    InstructionPipeline pipeline(trace);
    trace.run(clock, 0, 1);
    Counters totals{};
    const u64 target = u64(rounds) * slots_per_simd * simds_per_cu * compute_units;
    u64 last_grant = 0;
    bool sampled_final = false;
    for (u64 tick = 0; ; ++tick) {
        trace.advance_time(tick);
        if (tick % sample_period == 0) {
            for (unsigned m = 0; m < metrics.size(); ++m) trace.emit(metrics[m], totals[m]);
            sampled_final = totals[0] == target;
        }
        for (unsigned cu = 0; cu < compute_units; ++cu) {
            auto& unit = units[cu];
            trace.emit(unit.memory_busy, tick < unit.memory_busy_until);
            auto grants = dispatch(unit, cu, rounds, tick, pipeline, totals);
            trace.emit(unit.dispatch_busy, grants);
            if (grants) last_grant = tick;
        }
        if (sampled_final && tick >= last_grant + memory_latency) {
            trace.stop(clock, tick);
            break;
        }
    }
    trace.close();
    return 100.0 * target / ((last_grant + 1) * compute_units * simds_per_cu);
}

Clock::time_point load(const std::string& path, unsigned rounds) {
    vt::Reader reader(path, {.verify_checksums = false});
    std::vector<std::vector<vt::Record>> tracks;
    for (unsigned cu = 0; cu < compute_units; ++cu) {
        auto prefix = "gpu.cu" + std::to_string(cu) + ".";
        auto simd = prefix + "simd" + std::to_string(cu % simds_per_cu) + ".";
        auto wave = reader.find_generator(simd + "wave" + std::to_string(cu % slots_per_simd)).value();
        auto& instructions = tracks.emplace_back();
        reader.transactions({.generator = wave}, [&](const vt::Record& record) {
            const auto stages = record.stages();
            if (stages.size() != 5 && stages.size() != 8)
                throw std::runtime_error("incorrect wave pipeline depth: " + prefix);
            auto boundary = record.begin();
            for (const auto& stage : stages) {
                if (stage.begin != boundary || !stage.end || *stage.end <= stage.begin)
                    throw std::runtime_error("invalid wave pipeline stage: " + prefix);
                boundary = *stage.end;
            }
            if (boundary != record.end())
                throw std::runtime_error("incorrect wave retirement: " + prefix);
            instructions.push_back(record);
            return vt::Flow::next;
        });
        if (instructions.size() != rounds)
            throw std::runtime_error("incomplete wave track: " + prefix);
        std::ranges::sort(instructions, {}, &vt::Record::begin);
        if (rounds > 1 && std::ranges::adjacent_find(instructions, [](const auto& left, const auto& right) {
                return left.end() > right.begin();
            }) == instructions.end())
            throw std::runtime_error("wave instructions do not overlap: " + simd);
        for (const auto& site : {simd + "dispatch", prefix + "load_store"}) {
            if (site == prefix + "load_store" && cu >= compute_units / 2) continue;
            auto generator = reader.find_generator(site).value();
            auto& stages = tracks.emplace_back();
            reader.records({.generator = generator}, [&](const vt::Record& record) {
                if (record.kind() != vt::RecordKind::stage || !record.parent())
                    throw std::runtime_error("located stage lacks instruction owner: " + site);
                stages.push_back(record);
                return vt::Flow::next;
            });
            auto expected = rounds * slots_per_simd;
            if (stages.size() != expected)
                throw std::runtime_error("incomplete stage track: " + site);
        }
    }
    std::vector<std::vector<std::pair<u64, u64>>> samples;
    for (unsigned m = 0; m < 3; ++m) {
        auto signal = reader.find_signal(std::string("gpu.stats.") + metric_names[m]).value();
        auto& track = samples.emplace_back();
        reader.changes(signal, {}, [&](const vt::SignalChange& change) {
            const auto value = change.value.as_u64();
            if (change.time % sample_period != 0 ||
                (track.empty() ? change.time != 0 || value != 0 : value <= track.back().second))
                throw std::runtime_error("incorrect GPU statistic");
            track.emplace_back(change.time, value);
            return vt::Flow::next;
        });
        const u64 instructions = u64(rounds) * compute_units * simds_per_cu * slots_per_simd;
        if (track.empty() || track.back().second != (m == 0 ? instructions : instructions / opcodes.size()))
            throw std::runtime_error("incomplete GPU statistic");
    }
    return Clock::now();
}
} // namespace

double gpu_trace(const std::string& operation, const std::string& path, unsigned scale, double& utilization) {
    auto rounds = std::max(1u, instructions_per_slot / scale);
    auto start = Clock::now();
    if (operation == "write") {
        utilization = generate(path, rounds);
        return std::chrono::duration<double>(Clock::now() - start).count();
    }
    if (operation == "read")
        return std::chrono::duration<double>(load(path, rounds) - start).count();
    throw std::runtime_error("unknown GPU trace operation");
}
