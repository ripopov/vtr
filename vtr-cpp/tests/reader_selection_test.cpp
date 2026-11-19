#include "vtr_logging.h"
#include "vtr_reader.h"
#include "vtr_writer.h"
#include <algorithm>
#include <array>
#include <filesystem>
#include <iostream>
#include <stdexcept>

namespace vt = vtr;

void check(bool condition, const char* message) {
    if (!condition)
        throw std::runtime_error(message);
}

struct Expected {
    vt::RecordId owner, stage, first, repeated;
    vt::GeneratorId source;
    std::string payload;
};

void interleaved_batch_expansion(const std::filesystem::path& path) {
    vt::WriterOptions options;
    options.mode = vt::ExecutionMode::inline_;
    options.encoding.page_bytes = 256;
    vt::Writer writer(path, options);
    const std::array sources{writer.transactions<std::string>({.name = "left"}),
                             writer.transactions<std::string>({.name = "right"})};
    auto stages = writer.stages<std::string>({.name = "execute"});
    auto events = writer.events<std::string>({.name = "retired"});
    std::vector<Expected> expected;
    for (std::uint64_t i = 0; i < 48; ++i) {
        auto text = "instruction " + std::to_string(i);
        auto source = sources[i / 8 % 2];
        auto owner = writer.begin_at(source, i * 10, text);
        auto stage = writer.begin_at(stages, owner, i * 10 + 1, text);
        writer.end_at(stage, i * 10 + 4);
        auto first = writer.event_at(events, owner, i * 10 + 7, text);
        auto repeated = writer.event_at(events, owner, i * 10 + 7, text);
        writer.end_at(owner, i * 10 + 8);
        expected.push_back({owner.id(), stage.id(), first, repeated, source.id(), text});
        if (i % 16 == 15)
            writer.flush();
    }
    writer.close();
    for (std::size_t limit : {0, 512, 1 << 20}) {
        std::vector<vt::Expansion> retained;
        {
            vt::Reader reader(path, {.owner_cache_entries = 0,
                                     .located_page_cache_bytes = 0,
                                     .selection_index_bytes = limit});
            for (auto source : {sources[1], sources[0], sources[1]}) {
                std::vector<vt::Record> owners;
                reader.transactions({.generator = source.id()}, [&](const auto& record) {
                    owners.push_back(record);
                    return vt::Flow::next;
                });
                std::vector<vt::RecordId> wanted;
                for (const auto& row : expected)
                    if (row.source == source.id())
                        wanted.push_back(row.owner);
                check(owners.size() == wanted.size(), "generator selection lost owners");
                for (std::size_t i = 0; i < owners.size(); ++i)
                    check(owners[i].id() == wanted[i], "generator selection changed order");
                std::reverse(owners.begin(), owners.end());
                owners.push_back(owners.front());
                retained = reader.expand_many(owners);
                check(retained.size() == owners.size(), "batch expansion lost repeated owners");
                for (std::size_t i = 0; i < owners.size(); ++i) {
                    const auto& expansion = retained[i];
                    const auto& row =
                        *std::find_if(expected.begin(), expected.end(), [&](const auto& entry) {
                            return entry.owner == owners[i].id();
                        });
                    check(expansion.owner.id() == row.owner && expansion.complete &&
                              expansion.missing_blocks.empty(),
                          "batch expansion changed owners");
                    const std::array children{row.stage, row.first, row.repeated};
                    check(expansion.located.size() == children.size(),
                          "batch expansion lost occurrences");
                    for (std::size_t j = 0; j < children.size(); ++j)
                        check(expansion.located[j].id() == children[j] &&
                                  expansion.located[j].parent() == row.owner &&
                                  expansion.located[j].payload().template as<std::string>() ==
                                      row.payload,
                              "batch expansion mixed children between owners");
                }
                check(reader.cache_stats().selection_bytes <= limit,
                      "selection index exceeded budget");
                std::size_t stopped = 0;
                reader.transactions({.generator = source.id()}, [&](const auto& record) {
                    check(record.id() == wanted[stopped], "cancelled query changed order");
                    if (!stopped) {
                        check(reader.lookup(record.id())->id() == record.id(),
                              "nested lookup lost owner");
                        reader.clear_cache();
                    }
                    return ++stopped < 3 ? vt::Flow::next : vt::Flow::stop;
                });
                check(stopped == 3, "generator query ignored cancellation");
            }
            check(reader.expand_many({}).empty(), "empty batch produced owners");
            static_cast<void>(reader.validate());
            reader.clear_cache();
            check(reader.cache_stats().selection_bytes == 0, "selection index did not clear");
        }
        check(retained.front().located.front().payload().as<std::string>() ==
                  retained.front().owner.payload().as<std::string>(),
              "batch payload expired with reader");
        auto other_path = path.parent_path() / "other.vtr";
        vt::Writer(other_path).close();
        vt::Reader other(other_path);
        bool rejected = false;
        try {
            const std::array owners{retained.front().owner};
            static_cast<void>(other.expand_many(owners));
        } catch (const vt::Error& error) {
            rejected = error.code() == vt::ErrorCode::wrong_recording;
        }
        check(rejected, "batch expansion accepted another recording's owner");
    }
}

void numeric_selection(const std::filesystem::path& path) {
    vt::WriterOptions options;
    options.mode = vt::ExecutionMode::inline_;
    options.encoding.page_bytes = 512;
    vt::Writer writer(path, options);
    using Payload = std::array<std::uint64_t, 3>;
    const std::array sources{writer.transactions<Payload>({.name = "left"}),
                             writer.transactions<Payload>({.name = "right"})};
    std::vector<vt::RecordId> ids;
    for (std::uint64_t i = 0; i < 16; ++i) {
        auto owner = writer.begin_at(sources[i / 4 % 2], i * 10,
                                     Payload{UINT64_MAX - i, i, UINT64_C(1) << i});
        writer.end_at(owner, i * 10 + 5);
        ids.push_back(owner.id());
    }
    writer.close();
    std::optional<vt::PayloadView> saved_payload;
    std::optional<vt::Record> saved_record;
    {
        vt::Reader stream(path);
        stream.transactions({}, [&](const vt::Record& record) {
            if (record.id() == ids[1])
                saved_payload = record.payload();
            if (record.id() == ids[2])
                saved_record = record;
            return vt::Flow::next;
        });
    }
    check(saved_payload && saved_payload->as<Payload>() == Payload{UINT64_MAX - 1, 1, 2} &&
              saved_record && saved_record->id() == ids[2] &&
              saved_record->payload().as<Payload>() == Payload{UINT64_MAX - 2, 2, 4},
          "streaming later transactions changed a retained record or payload");

    vt::Reader reader(path);
    for (unsigned source : {0, 1, 0}) {
        const std::vector<unsigned> expected =
            source ? std::vector<unsigned>{4, 5, 6, 7} : std::vector<unsigned>{1, 2, 3, 8, 9};
        std::size_t count = 0;
        reader.transactions(
            {.generator = sources[source].id(), .time = {15, 95}}, [&](const auto& record) {
                auto i = expected.at(count++);
                check(record.id() == ids[i] && record.begin() == i * 10 &&
                          record.end() == i * 10 + 5 &&
                          record.payload().template as<Payload>() ==
                              Payload{UINT64_MAX - i, i, UINT64_C(1) << i},
                      "numeric track query lost fields or exposed a skipped payload");
                return vt::Flow::next;
            });
        check(count == expected.size(), "numeric track query lost an interval boundary");
    }
    static_cast<void>(reader.validate());
}

void mixed_lookup(const std::filesystem::path& path) {
    vt::WriterOptions options;
    options.mode = vt::ExecutionMode::inline_;
    options.encoding.page_bytes = 256;
    vt::Writer writer(path, options);
    auto source = writer.transactions<std::string>({.name = "instructions"});
    auto scalar = writer.transactions<std::uint64_t>({.name = "counter"});
    auto stages = writer.stages<std::string>({.name = "execute"});
    auto events = writer.events<std::string>({.name = "retired"});
    auto logger = writer.logger({.name = "diagnostics"});
    auto message = vt::logging::declare<std::uint64_t>(writer, {.format = "value {}"});
    auto clock = writer.clock({.name = "clock"});
    auto stretch = writer.run(clock, 0, 2);
    auto name = writer.intern("internal");
    auto key = writer.intern("vtr.label");
    auto long_owner = writer.begin_at(source, 0, std::string("long operation"));

    struct Row {
        vt::RecordId owner, event, embedded, stage, located;
        std::string payload;
    };

    std::vector<Row> expected;
    for (std::uint64_t i = 0; i < 48; ++i) {
        auto text = "instruction " + std::to_string(i);
        auto owner = writer.begin_at(source, i * 10, text);
        auto event =
            writer.embedded_event(owner, i * 10 + 1, name, vt::Attributes{{key, vt::Value(text)}});
        auto embedded = writer.embedded_stage(owner, i * 10 + 2, name, name, i * 10 + 4);
        auto stage = writer.begin_at(stages, owner, i * 10 + 3, text);
        writer.end_at(stage, i * 10 + 5);
        auto located = writer.event_at(events, owner, i * 10 + 6, text);
        writer.end_at(owner, i * 10 + 8);
        expected.push_back({owner.id(), event, embedded, stage.id(), located, text});
        if (i % 8 == 7)
            writer.flush();
    }
    auto number = writer.begin_at(scalar, 500, UINT64_MAX);
    writer.end_at(number, 501);
    auto log = writer.log_at(logger, message, 501, std::uint64_t{7}, long_owner);
    writer.end_at(long_owner, 502);
    writer.stop(clock, 504);
    writer.close();
    const auto& row = expected[17];
    const std::array ids{row.stage,       long_owner.id(), row.event, vt::RecordId(UINT64_MAX),
                         vt::RecordId(0), row.owner,       row.owner, row.embedded,
                         number.id(),     row.located,     stretch,   log};
    for (std::size_t budget : {0, 512, 1 << 20}) {
        std::vector<std::optional<vt::Record>> records(ids.size());
        std::vector<std::optional<vt::RecordSummary>> summaries(ids.size());
        {
            vt::Reader reader(path, {.owner_cache_entries = 0,
                                     .located_page_cache_bytes = 0,
                                     .selection_index_bytes = budget});
            reader.lookup_many(ids, [&](std::size_t index, const auto& record) {
                check(record.id() == ids[index] && !records[index], "lookup lost input occurrence");
                records[index] = record;
                return vt::Flow::next;
            });
            check(!records[3] && !records[4], "lookup returned missing records");
            for (auto index : {0, 5, 6, 9})
                check(records[index]->payload().template as<std::string>() == row.payload,
                      "lookup changed owner or located payload");
            check(records[1]->payload().template as<std::string>() == "long operation" &&
                      records[8]->payload().template as<std::uint64_t>() == UINT64_MAX,
                  "lookup lost overlapping block or scalar record");
            check(records[2]->kind() == vt::RecordKind::embedded_event &&
                      records[7]->kind() == vt::RecordKind::embedded_stage &&
                      records[2]->parent() == row.owner && records[2]->attributes().size() == 1,
                  "lookup changed embedded metadata");
            check(records[7]->begin() == 172 && records[7]->end() == 174 &&
                      records[7]->name() == name && records[7]->lane() == name,
                  "lookup changed embedded interval or names");
            check(records[10]->kind() == vt::RecordKind::clock && records[10]->begin() == 0 &&
                      records[10]->end() == 504 && records[11]->kind() == vt::RecordKind::log &&
                      records[11]->payload()["value"].template as<std::uint64_t>() == 7,
                  "lookup changed clock or per-callsite log schema");
            check(records[5]->events()[0].id == row.event &&
                      records[5]->stages()[0].id == row.embedded &&
                      !records[5]->child_blocks().empty(),
                  "lookup omitted owner detail");
            reader.summaries(ids, [&](std::size_t index, const auto& summary) {
                const auto& record = *records[index];
                check(summary.id() == record.id() && summary.kind() == record.kind() &&
                          summary.parent() == record.parent() &&
                          summary.generator() == record.generator() &&
                          summary.attributes().size() == record.attributes().size(),
                      "summary changed identity or attributes");
                summaries[index] = summary;
                return vt::Flow::next;
            });
            check(!summaries[3] && !summaries[4], "summary returned missing records");
            std::size_t count = 0;
            reader.lookup_many(ids, [&](std::size_t index, const auto& record) {
                ++count;
                reader.clear_cache();
                check(reader.lookup(ids[index])->id() == record.id(), "nested lookup lost record");
                return vt::Flow::stop;
            });
            check(count == 1, "lookup ignored cancellation");
            reader.summaries({}, [](auto, const auto&) -> vt::Flow {
                throw std::runtime_error("empty request returned a summary");
            });
            static_cast<void>(reader.validate());
        }
        check(records[5]->payload().as<std::string>() == row.payload &&
                  summaries[5]->payload().as<std::string>() == row.payload &&
                  summaries[8]->payload().as<std::uint64_t>() == UINT64_MAX,
              "selected payload expired with reader");
    }
}

int main(int argc, char** argv) {
    try {
        auto root = std::filesystem::path(argc > 1 ? argv[1] : "reader-selection-fixtures");
        std::filesystem::create_directories(root);
        interleaved_batch_expansion(root / "interleaved.vtr");
        numeric_selection(root / "numeric.vtr");
        mixed_lookup(root / "selected.vtr");
    } catch (const std::exception& error) {
        std::cerr << error.what() << '\n';
        return 1;
    }
}
