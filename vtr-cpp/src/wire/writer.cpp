#include "containers.h"
#include "format.h"
#include "handoff.h"
#include <cerrno>
#include <cstdio>
#include <limits>
#if defined(__GLIBC__)
#include <stdio_ext.h>
#endif
#if defined(__APPLE__)
#include <stdlib.h>
#else
#include <sys/random.h>
#endif

namespace vtr::detail::wire {
using namespace detail;

namespace {
struct WaveColumn {
    SignalKind kind;
    bool event = false, emitted = false;
    std::uint8_t last_code = 255;
    std::uint32_t last_index = 0;
    std::uint64_t last_scalar = 0;
    std::size_t count = 0, compact_count = 0;
    Bytes headers, values;
    Bytes last, frame;
    std::uint64_t repeated_header = UINT64_MAX;

    // All two-state words up to 64 bits enter through emit_scalar. Fixed-size
    // stores may overlap the next word; the encoder only sees the written prefix.
    void scalar(std::uint64_t value) {
        const auto width = last.size();
        const auto offset = count * width;
        if (values.size() - offset < sizeof(value)) [[unlikely]] {
            require(offset <= values.max_size() - sizeof(value), "waveform column too large",
                    ErrorCode::encoding);
            const auto growth = std::min(values.size(), values.max_size() - values.size());
            values.resize(std::max(offset + sizeof(value), values.size() + growth));
        }
        if constexpr (std::endian::native == std::endian::little)
            std::memcpy(values.data() + offset, &value, sizeof(value));
        else
            for (std::size_t i = 0; i < width; ++i)
                values[offset + i] = static_cast<std::uint8_t>(value >> (8 * i));
    }

    void expand_headers(Bytes& out) const {
        if (count < 3 || repeated_header == UINT64_MAX)
            return;
        if (repeated_header < 128) {
            out.insert(out.end(), count - 2, static_cast<std::uint8_t>(repeated_header));
        } else {
            for (std::size_t i = 2; i < count; ++i)
                put(out, repeated_header);
        }
    }

    std::size_t header_bytes() const {
        if (count < 3 || repeated_header == UINT64_MAX)
            return headers.size();
        const auto width = std::max(1u, (unsigned(std::bit_width(repeated_header)) + 6) / 7);
        return headers.size() + (count - 2) * width;
    }

    void header(std::uint64_t entry) {
        if (count >= 2) {
            if (entry == repeated_header)
                return;
            if (repeated_header != UINT64_MAX) {
                expand_headers(headers);
                repeated_header = UINT64_MAX;
            }
        } else if (count == 1) {
            repeated_header = entry;
        }
        put(headers, entry);
    }
};

std::size_t value_width(const WaveColumn& c) {
    if (c.kind.type == SignalKind::real) {
        return 8;
    }
    if (c.kind.type == SignalKind::bits && c.kind.width > 1) {
        if (c.compact_count == c.count) {
            return (c.kind.width + 7) / 8;
        }
        if (c.compact_count == 0) {
            return c.kind.packed_size();
        }
    }
    return 0;
}

std::uint64_t wave_word(const std::uint8_t* data, std::size_t width) {
    if constexpr (std::endian::native == std::endian::little) {
        switch (width) {
        case 1:
            return *data;
        case 2: {
            std::uint16_t v;
            std::memcpy(&v, data, 2);
            return v;
        }
        case 4: {
            std::uint32_t v;
            std::memcpy(&v, data, 4);
            return v;
        }
        case 8: {
            std::uint64_t v;
            std::memcpy(&v, data, 8);
            return v;
        }
        }
    }
    std::uint64_t result = 0;
    for (std::size_t b = 0; b < width; ++b)
        result |= std::uint64_t(data[b]) << (8 * b);
    return result;
}

// A repeated finite difference identifies counters and addresses without running
// trial compressors on unrelated columns in the same waveform group.
bool use_delta(View values, std::size_t width) {
    if (!width || width > 8 || values.size() < width * 5)
        return false;
    const auto samples = std::min<std::size_t>(values.size() / width, 24);
    auto word = [&](std::size_t index) { return wave_word(values.data() + index * width, width); };
    auto previous = word(0);
    std::uint64_t last_delta = 0;
    std::size_t repeated = 0;
    for (std::size_t i = 1; i < samples; ++i) {
        auto value = word(i);
        auto delta = value - previous;
        repeated += i > 1 && delta == last_delta;
        previous = value;
        last_delta = delta;
    }
    return repeated * 2 >= samples - 2;
}

bool append_regular_words(Bytes& out, const WaveColumn& column, std::size_t width) {
    if (column.count < 16 || column.count > implicit_tick_limit ||
        column.kind.type != SignalKind::bits || column.kind.states != 2 || width > 8 || !width)
        return false;
    Cursor headers(column.headers);
    const auto first = headers.var() >> 1;
    const auto step = column.repeated_header;
    if (step == UINT64_MAX || !(step & 1) || step < 3)
        return false;

    out.push_back(0);
    put(out, column.count);
    put(out, first);
    put(out, step >> 1);
    const auto mode = out.size();
    out.push_back(0);
    if (use_delta(column.values, width)) {
        auto value = [&](std::size_t i) {
            return wave_word(column.values.data() + i * width, width);
        };
        const auto mask = UINT64_MAX >> (64 - column.kind.width);
        std::size_t start = 0;
        while (start < column.count && out.size() - mode <= column.values.size()) {
            const auto initial = value(start);
            auto end = start + 1;
            auto previous = initial;
            std::uint64_t stride = 0;
            if (end < column.count) {
                previous = value(end++);
                stride = (previous - initial) & mask;
                while (end < column.count) {
                    auto next = value(end);
                    if (((next - previous) & mask) != stride)
                        break;
                    previous = next;
                    ++end;
                }
            }
            put(out, end - start);
            put(out, initial);
            if (end - start > 1)
                put(out, stride);
            start = end;
        }
        if (start == column.count && out.size() - mode <= column.values.size()) {
            out[mode] = 1;
            return true;
        }
        out.resize(mode + 1);
    }
    append(out, column.values);
    return true;
}

void append_column(Bytes& out, const WaveColumn& c) {
    if (!c.count)
        return;
    if (c.kind.type == SignalKind::bits && c.kind.width == 1) {
        if (c.count >= 16 && c.count <= implicit_tick_limit && c.repeated_header != UINT64_MAX) {
            Cursor entries(c.headers);
            auto first = entries.var();
            auto step = c.repeated_header;
            if ((first & 31) <= 3 && (first & 1) && step && !(step & 1)) {
                out.push_back(0);
                put(out, c.count);
                put(out, first);
                put(out, step >> 1);
                return;
            }
        }
        append(out, c.headers);
        c.expand_headers(out);
        return;
    }
    auto width = value_width(c);
    if (append_regular_words(out, c, width))
        return;
    bool delta = use_delta(c.values, width);
    put(out, (c.header_bytes() << 2) | (delta ? 2 : 0) |
                 (delta && !c.compact_count && c.kind.type == SignalKind::bits ? 1 : 0));
    append(out, c.headers);
    c.expand_headers(out);
    if (delta)
        append(out, transform(c.values, width, 2, false));
    else
        append(out, c.values);
}

struct EncodedWave {
    Bytes payload;
    std::vector<Bytes> containers;
    std::vector<Id> dirty;

    Bytes joined() && {
        auto size = payload.size();
        for (const auto& container : containers) {
            require(container.size() <= SIZE_MAX - size, "wave section length overflow");
            size += container.size();
        }
        payload.reserve(size);
        for (auto& container : containers) {
            append(payload, container);
            Bytes{}.swap(container);
        }
        return std::move(payload);
    }
};

struct CapturedTimes {
    Time first = 0, last = 0;
    std::uint32_t count = 0;
    Bytes deltas;

    void write_prefix(Bytes& out) const {
        put(out, first);
        if (count == 2)
            put(out, last - first);
        else
            out.insert(out.end(), count - 1, 1);
    }

    void append_time(Time time) {
        if (!count)
            first = time;
        else if (count >= 2 && (!deltas.empty() || time - last != 1 || last - first != count - 1)) {
            if (deltas.empty()) {
                if (count >= 8 && count <= implicit_tick_limit && last - first == count - 1) {
                    put(deltas, first);
                    deltas.push_back(0);
                    put(deltas, count);
                } else {
                    write_prefix(deltas);
                }
            }
            put(deltas, time - last);
        }
        last = time;
        ++count;
    }

    void clear() {
        count = 0;
        deltas.clear();
    }

    Bytes encoded(const WriterOptions& options) const {
        if (!deltas.empty())
            return compress(deltas, options.codec, options.compression_level);
        if (count <= implicit_tick_limit && last - first == count - 1)
            return {};
        Bytes explicit_deltas;
        write_prefix(explicit_deltas);
        return compress(explicit_deltas, options.codec, options.compression_level);
    }
};

struct WaveEncoder {
    const WriterOptions& options;
    std::span<const WaveColumn> waves;
    const CapturedTimes& times;
    std::span<const Id> previous_dirty;

    Bytes run(std::size_t first, std::size_t end, const std::vector<bool>& alias) {
        // Leave room for the column lengths so the compressor can consume the
        // encoded columns in place, even when their varints have different widths.
        const auto prefix = (end - first) * 10;
        Bytes raw(prefix), lengths;
        lengths.reserve(end - first);
        for (auto signal = first; signal < end; ++signal) {
            const auto start = raw.size();
            if (!alias[signal])
                append_column(raw, waves[signal]);
            put(lengths, raw.size() - start);
        }
        auto start = prefix - lengths.size();
        std::copy(lengths.begin(), lengths.end(), raw.begin() + start);
        return compress(View(raw).subspan(start), options.codec, options.compression_level);
    }

    EncodedWave encode() {
        const auto groups = static_cast<std::uint32_t>((waves.size() + options.group_size - 1) /
                                                       options.group_size);
        std::vector<Id> dirty;
        std::vector<Bytes> containers;
        std::vector<Id> alias_of(waves.size(), none);
        std::vector<bool> alias(waves.size(), false);
        HashMap<std::uint64_t, Id> duplicates;
        duplicates.reserve(waves.size());
        std::vector<Id> next_candidate(waves.size(), none);
        for (Id s = 0; s < waves.size(); ++s) {
            if (waves[s].count) {
                auto& c = waves[s];
                auto hash_bytes = [](const Bytes& b) {
                    if (b.empty())
                        return std::uint64_t{0};
                    std::string_view bytes(reinterpret_cast<const char*>(b.data()), b.size());
                    if (bytes.size() <= 128)
                        return std::uint64_t(StringHash{}(bytes));
                    return std::uint64_t(
                        StringHash{}(bytes.substr(0, 64)) ^
                        std::rotl(StringHash{}(bytes.substr(bytes.size() - 64)), 23) ^
                        bytes.size());
                };
                auto hash = hash_bytes(c.headers) ^ std::rotl(hash_bytes(c.values), 17) ^ c.count ^
                            std::rotl(c.repeated_header, 7);
                auto [entry, inserted] = duplicates.try_emplace(hash, none);
                (void)inserted;
                // Limit comparisons when many unequal columns share the sampled prefix and suffix.
                unsigned remaining = 8;
                for (auto other = entry->second; other != none && remaining--;
                     other = next_candidate[other]) {
                    if (waves[other].kind == c.kind && waves[other].count == c.count &&
                        waves[other].repeated_header == c.repeated_header &&
                        waves[other].headers == c.headers && waves[other].values == c.values) {
                        alias_of[s] = other;
                        alias[s] = true;
                        break;
                    }
                }
                if (!alias[s]) {
                    next_candidate[s] = entry->second;
                    entry->second = s;
                }
            }
        }
        for (Id g = 0; g < groups; ++g) {
            auto first = std::size_t(g) * options.group_size,
                 end = std::min(first + options.group_size, waves.size());
            if (std::none_of(waves.begin() + first, waves.begin() + end,
                             [](auto& c) { return c.count != 0; })) {
                continue;
            }
            dirty.push_back(g);
            Bytes container, frame;
            put(container, end - first);
            std::size_t count = 0;
            for (auto s = first; s < end; ++s) {
                count += alias[s];
            }
            put(container, count);
            for (auto s = first; s < end; ++s) {
                if (alias[s]) {
                    put(container, s - first);
                    put(container, alias_of[s]);
                }
            }
            for (auto s = first; s < end; ++s) {
                if (waves[s].kind.type == SignalKind::varlen) {
                    blob(frame, waves[s].frame);
                } else {
                    append(frame, waves[s].frame);
                }
            }
            blob(container, compress(frame, options.codec, options.compression_level));

            struct Run {
                std::size_t n;
                unsigned x;
                Bytes bytes;
            };

            std::vector<Run> runs;
            for (auto begin = first; begin < end;) {
                auto stop = begin;
                std::size_t size = 0;
                do {
                    size += waves[stop].header_bytes() + waves[stop].values.size() + 10;
                    ++stop;
                } while (stop < end && stop - begin < 64 && size < 65536);
                runs.push_back({stop - begin, 2, run(begin, stop, alias)});
                begin = stop;
            }
            put(container, runs.size());
            for (auto& r : runs) {
                put(container, r.n);
                put(container, r.x);
                put(container, r.bytes.size());
            }
            auto length = container.size();
            for (const auto& r : runs) {
                require(r.bytes.size() <= container.max_size() - length,
                        "wave group size overflow");
                length += r.bytes.size();
            }
            container.reserve(length);
            for (const auto& r : runs)
                append(container, r.bytes);
            containers.push_back(std::move(container));
        }
        auto tt = times.encoded(options);
        Bytes payload;
        fixed(payload, times.first);
        fixed(payload, times.last);
        fixed<std::uint32_t>(payload, times.count);
        fixed<std::uint32_t>(payload, waves.size());
        fixed(payload, options.group_size);
        fixed<std::uint32_t>(payload, dirty.size());
        fixed(payload, groups);
        fixed<std::uint32_t>(payload, tt.size());
        append(payload, tt);
        std::uint64_t at = 0;
        for (std::size_t i = 0; i < dirty.size(); ++i) {
            fixed(payload, dirty[i]);
            fixed<std::uint32_t>(payload, containers[i].size());
            fixed(payload, at);
            at += containers[i].size();
        }
        for (auto previous : previous_dirty) {
            fixed(payload, previous);
        }
        return {std::move(payload), std::move(containers), std::move(dirty)};
    }
};

void reset_column(WaveColumn& c) {
    c.headers.clear();
    c.values.clear();
    if (c.kind.type == SignalKind::bits && c.kind.states == 2 && c.kind.width <= 64 && c.emitted) {
        c.last.clear();
        append_scalar(c.last, c.last_scalar, (c.kind.width + 7) / 8);
    }
    c.frame = c.last;
    c.count = c.compact_count = 0;
    c.last_index = 0;
    c.last_code = 255;
    c.repeated_header = UINT64_MAX;
}

std::size_t wave_add(std::size_t a, std::size_t b) {
    return b > SIZE_MAX - a ? SIZE_MAX : a + b;
}

std::size_t wave_mul(std::size_t a, std::size_t b) {
    return a && b > SIZE_MAX / a ? SIZE_MAX : a * b;
}

struct WaveBatch {
    WriterOptions options;
    std::vector<WaveColumn> waves;
    CapturedTimes times;
    std::vector<Id> previous_dirty;

    std::size_t charge() const {
        auto owned =
            wave_add(wave_mul(waves.capacity(), sizeof(WaveColumn)),
                     wave_add(times.deltas.capacity(), wave_mul(previous_dirty.capacity(), 4)));
        auto encoded =
            wave_add(4096, wave_add(wave_mul(times.count, 10), wave_mul(waves.size(), 128)));
        for (const auto& column : waves) {
            for (auto bytes :
                 {column.frame.capacity(), column.headers.capacity(), column.values.capacity()}) {
                owned = wave_add(owned, bytes);
            }
            for (auto bytes : {column.frame.size(), column.header_bytes(), column.values.size()}) {
                encoded = wave_add(encoded, wave_mul(bytes, 2));
            }
        }
        return wave_add(owned, wave_mul(encoded, 12));
    }

    Bytes encode() const {
        WaveEncoder encoder{options, waves, times, previous_dirty};
        return std::move(encoder.encode()).joined();
    }
};
} // namespace

struct Writer::Impl {
    WriterOptions options;
    Meta meta;
    FILE* file = nullptr;
    bool closed = false, meta_written = false, active = true, incomplete = false;
    std::uint64_t offset = 32, wave_records = 0;
    std::size_t wave_capture_bytes = 0, peak_wave_capture_bytes = 0;
    Time now = 0;
    std::vector<Section> directory;
    std::unique_ptr<vtr::detail::engine::detail::Handoff> handoff;
    // Interned views must survive ID-index growth and dictionary rehash.
    std::vector<std::unique_ptr<char[]>> string_chunks;
    std::size_t string_remaining = 0, string_offset = 0;
    std::vector<std::string_view> strings{std::string_view("")};
    HashMap<std::string_view, Id> interned{{std::string_view(""), 0}};
    std::vector<Node> nodes;
    std::vector<WaveColumn> waves;
    std::size_t written_strings = 0, written_nodes = 0, written_signals = 0;
    std::vector<std::string> values;
    HashMap<std::string, Id> interned_values;
    std::size_t written_values = 0;
    CapturedTimes times;
    std::vector<std::pair<Time, bool>> blackout;
    std::vector<std::uint32_t> previous_dirty;
    std::uint32_t block_index = 0;
    TraceId recording{};

    Impl(const std::string& path, WriterOptions opts) : options(opts) {
        do {
#if defined(__APPLE__)
            ::arc4random_buf(recording.data(), recording.size());
#else
            std::size_t filled = 0;
            while (filled < recording.size()) {
                auto n = ::getrandom(recording.data() + filled, recording.size() - filled, 0);
                if (n < 0 && errno == EINTR) {
                    continue;
                }
                require(n > 0, "cannot generate recording identity", ErrorCode::io);
                filled += static_cast<std::size_t>(n);
            }
#endif
        } while (std::all_of(recording.begin(), recording.end(), [](auto b) { return b == 0; }));
        require(opts.group_size && std::has_single_bit(opts.group_size) &&
                    opts.group_size <= (1u << 20),
                "invalid group size", ErrorCode::invalid_argument);
        require(opts.block_records > 0 && opts.codec <= Codec::zstd, "invalid writer options",
                ErrorCode::invalid_argument);
        meta.group_size = opts.group_size;
        file = std::fopen(path.c_str(), "wb");
        require(file, "cannot create VTR file", ErrorCode::io);
#if defined(__GLIBC__)
        // The assembly/output thread owns the file exclusively, including close.
        __fsetlocking(file, FSETLOCKING_BYCALLER);
#endif
        try {
            Bytes header(magic.begin(), magic.end());
            fixed<std::uint16_t>(header, format_major);
            fixed<std::uint16_t>(header, format_minor);
            header.resize(16);
            append(header, recording);
            write(header);
            if (opts.workers)
                handoff = std::make_unique<vtr::detail::engine::detail::Handoff>(
                    vtr::detail::engine::detail::HandoffOptions{opts.workers, opts.queue_jobs,
                                                                opts.queue_bytes},
                    [this](const vtr::detail::engine::detail::SectionRequest& section,
                           View payload) {
                        std::array<View, 1> parts{payload};
                        write_section(section.kind, parts, section.begin, section.end,
                                      section.flags, section.block_number);
                    });
        } catch (...) {
            std::fclose(file);
            file = nullptr;
            throw;
        }
    }

    ~Impl() {
        if (handoff) {
            handoff->stop();
        }
        if (file) {
            std::fclose(file);
        }
    }

    void alive() const {
        require(!closed, "writer is closed", ErrorCode::invalid_state);
        if (handoff) {
            handoff->check_failure();
        }
    }

    void write(View data) {
        require(std::fwrite(data.data(), 1, data.size(), file) == data.size(), "VTR write failed",
                ErrorCode::io);
    }

    void section(std::uint32_t kind, View payload, std::uint64_t aux0 = 0, std::uint64_t aux1 = 0,
                 std::uint32_t flags = 0, std::uint64_t block_number = 0) {
        std::array<View, 1> parts{payload};
        section_parts(kind, parts, aux0, aux1, flags, block_number);
    }

    void section_parts(std::uint32_t kind, std::span<const View> parts, std::uint64_t aux0,
                       std::uint64_t aux1, std::uint32_t flags = 0,
                       std::uint64_t block_number = 0) {
        alive();
        if (!options.workers) {
            write_section(kind, parts, aux0, aux1, flags, block_number);
            return;
        }
        std::size_t length = 0;
        for (auto part : parts) {
            require(part.size() <= SIZE_MAX - length, "section length overflow");
            length += part.size();
        }
        auto payload = std::make_shared<Bytes>();
        payload->reserve(length);
        for (auto part : parts) {
            append(*payload, part);
        }
        require(payload->capacity() <= SIZE_MAX - 1024, "section charge overflow");
        auto charge = payload->capacity() + 1024;
        handoff->submit({kind, flags, aux0, aux1, block_number}, charge,
                        [payload] { return std::move(*payload); });
    }

    void write_section(std::uint32_t kind, std::span<const View> parts, std::uint64_t aux0,
                       std::uint64_t aux1, std::uint32_t flags = 0,
                       std::uint64_t block_number = 0) {
        std::uint64_t length = 0;
        std::uint32_t crc = 0;
        for (auto part : parts) {
            length += part.size();
            if (options.checksums && !part.empty()) {
                crc = checksum(part, crc);
            }
        }
        Bytes header;
        header.reserve(24);
        fixed(header, kind);
        fixed(header, flags);
        fixed(header, length);
        fixed(header, crc);
        fixed<std::uint32_t>(header, 0);
        write(header);
        for (auto part : parts) {
            if (!part.empty()) {
                write(part);
            }
        }
        require(std::fflush(file) == 0, "VTR flush failed", ErrorCode::io);
        directory.push_back({kind, flags, offset, length, aux0, aux1, block_number});
        offset += 24 + length;
    }

    Id intern(std::string_view value) {
        alive();
        validate_utf8(view(value));
        if (auto found = interned.find(value); found != interned.end())
            return found->second;
        require(strings.size() < none, "string limit reached", ErrorCode::invalid_argument);
        if (value.size() > string_remaining) {
            const auto size = std::max<std::size_t>(4096, value.size());
            string_chunks.push_back(std::make_unique_for_overwrite<char[]>(size));
            string_remaining = size;
            string_offset = 0;
        }
        auto* data = string_chunks.back().get() + string_offset;
        std::memcpy(data, value.data(), value.size());
        const std::string_view stable(data, value.size());
        string_offset += value.size();
        string_remaining -= value.size();
        const auto id = static_cast<Id>(strings.size());
        strings.push_back(stable);
        try {
            auto [found, inserted] = interned.try_emplace(stable, id);
            if (!inserted)
                strings.pop_back();
            return found->second;
        } catch (...) {
            strings.pop_back();
            throw;
        }
    }

    void parent(Id p) const {
        require(p == none || (p < nodes.size() && nodes[p].kind == Node::scope),
                "parent must be a scope", ErrorCode::invalid_argument);
    }

    void key(Id id) const {
        require(id < strings.size(), "unknown string identifier", ErrorCode::invalid_argument);
    }

    void declarations(bool hierarchy = true) {
        for (auto& a : meta.attrs) {
            key(a.key);
            validate_value(a.value, strings.size(), values.size());
        }
        validate_attrs(meta.attrs);
        if (written_strings < strings.size()) {
            Bytes raw;
            put(raw, written_strings);
            put(raw, strings.size() - written_strings);
            for (auto i = written_strings; i < strings.size(); ++i) {
                blob(raw, strings[i]);
            }
            section(2, compress(raw, options.codec, options.compression_level), written_strings,
                    strings.size() - written_strings);
            written_strings = strings.size();
        }
        if (written_values < values.size()) {
            Bytes raw;
            put(raw, written_values);
            put(raw, values.size() - written_values);
            for (auto i = written_values; i < values.size(); ++i)
                blob(raw, values[i]);
            section(11, compress(raw, options.codec, options.compression_level), written_values,
                    values.size() - written_values);
            written_values = values.size();
        }
        if (!meta_written) {
            validate_utf8(view(meta.writer));
            validate_utf8(view(meta.date));
            validate_utf8(view(meta.comment));
            Bytes raw;
            put(raw, 1);
            sint(raw, static_cast<std::uint64_t>(meta.timescale));
            sint(raw, static_cast<std::uint64_t>(meta.time_zero));
            raw.push_back(meta.file_type);
            blob(raw, meta.writer);
            blob(raw, meta.date);
            blob(raw, meta.comment);
            put(raw, options.group_size);
            encode_attrs(raw, meta.attrs);
            section(1, raw);
            meta_written = true;
        }
        if (hierarchy && written_nodes < nodes.size()) {
            Bytes raw;
            put(raw, written_nodes);
            put(raw, nodes.size() - written_nodes);
            for (auto i = written_nodes; i < nodes.size(); ++i) {
                auto& n = nodes[i];
                raw.push_back(n.kind);
                put(raw, n.parent == none ? 0 : i - n.parent);
                put(raw, n.name);
                switch (n.kind) {
                case Node::scope:
                    put(raw, n.type);
                    put(raw, n.aux);
                    break;
                case Node::generator:
                    put(raw, n.aux);
                    put(raw, n.payload_type);
                    break;
                case Node::enum_table:
                    put(raw, n.entries().size());
                    for (auto [a, b] : n.entries()) {
                        put(raw, a);
                        put(raw, b);
                    }
                    break;
                case Node::variable: {
                    put(raw, n.type);
                    raw.push_back(n.direction);
                    put(raw, written_signals - n.signal);
                    raw.push_back(!n.alias);
                    if (!n.alias) {
                        auto k = waves[n.signal].kind;
                        raw.push_back(k.type == SignalKind::bits   ? (k.states == 2   ? 0
                                                                      : k.states == 4 ? 1
                                                                                      : 2)
                                      : k.type == SignalKind::real ? 3
                                                                   : 4);
                        if (k.type == SignalKind::bits) {
                            put(raw, k.width);
                        }
                        ++written_signals;
                    }
                    break;
                }
                }
                encode_attrs(raw, n.attributes());
            }
            section(3, compress(raw, options.codec, options.compression_level), written_nodes,
                    nodes.size() - written_nodes);
            written_nodes = nodes.size();
        }
    }

    void capture_bytes(std::size_t bytes) {
        require(bytes <= SIZE_MAX - wave_capture_bytes, "wave capture byte overflow");
        wave_capture_bytes += bytes;
        peak_wave_capture_bytes = std::max(peak_wave_capture_bytes, wave_capture_bytes);
    }

    bool wave_full() const {
        return wave_records >= options.block_records ||
               (options.wave_bytes && wave_capture_bytes >= options.wave_bytes) ||
               times.count >= UINT32_MAX;
    }

    void prepare_wave_change() {
        if (wave_full()) {
            flush_waves();
        }
    }

    void emit_scalar(Id signal, std::uint64_t value) {
        auto& p = *this;
        require(signal < p.waves.size(), "unknown signal", ErrorCode::invalid_argument);
        auto& c = p.waves[signal];
        auto k = c.kind;
        require(k.type == SignalKind::bits && k.width <= 64,
                "emit requires a vector of at most 64 bits", ErrorCode::invalid_argument);
        if (k.width < 64) {
            value &= (std::uint64_t{1} << k.width) - 1;
        }
        if (k.states == 2) {
            if (!p.active || (p.options.dedup && !c.event && c.emitted && value == c.last_scalar)) {
                return;
            }
            p.prepare_wave_change();
            if (p.times.count == 0) {
                p.times.append_time(p.now);
                p.capture_bytes(8);
            }
            auto index = static_cast<std::uint32_t>(p.times.count - 1);
            auto delta = std::uint64_t(index - c.last_index);
            if (k.width == 1) {
                auto code = static_cast<std::uint8_t>(value);
                c.header(c.last_code < 2 && code == (c.last_code ^ 1)
                             ? delta << 1
                             : (delta << 5) | (code << 1) | 1);
                c.last_code = code;
            } else {
                c.header((delta << 1) | 1);
                c.scalar(value);
            }
            c.last_scalar = value;
            c.emitted = true;
            c.last_index = index;
            ++c.count;
            ++c.compact_count;
            ++p.wave_records;
            p.capture_bytes(8 + (k.width + 7) / 8);
            return;
        }
        Bytes compact;
        append_scalar(compact, value, (k.width + 7) / 8);
        auto full = repack(compact, k.width, 2, k.states);
        p.add_value(signal, full, compact, true);
    }

    void add_value(Id signal, View full, View compact, bool is_compact) {
        alive();
        require(signal < waves.size(), "unknown signal", ErrorCode::invalid_argument);
        if (!active) {
            return;
        }
        auto& c = waves[signal];
        if (options.dedup && !c.event && c.emitted &&
            std::equal(full.begin(), full.end(), c.last.begin(), c.last.end())) {
            return;
        }
        prepare_wave_change();
        if (times.count == 0) {
            times.append_time(now);
            capture_bytes(8);
        }
        auto index = static_cast<std::uint32_t>(times.count - 1), dt = index - c.last_index;
        if (c.kind.type == SignalKind::bits && c.kind.width == 1) {
            auto code = full[0];
            auto entry = c.last_code < 2 && code == (c.last_code ^ 1)
                             ? std::uint64_t(dt) << 1
                             : (std::uint64_t(dt) << 5) | (code << 1) | 1;
            c.header(entry);
            c.last_code = code;
        } else {
            c.header(c.kind.type == SignalKind::bits ? (std::uint64_t(dt) << 1) | is_compact : dt);
            if (c.kind.type == SignalKind::varlen) {
                blob(c.values, full);
            } else {
                append(c.values, is_compact ? compact : full);
            }
        }
        c.last.assign(full.begin(), full.end());
        if (c.kind.type == SignalKind::bits && c.kind.states == 2 && c.kind.width <= 64) {
            c.last_scalar = 0;
            for (std::size_t i = 0; i < full.size(); ++i) {
                c.last_scalar |= std::uint64_t(full[i]) << (8 * i);
            }
        }
        c.emitted = true;
        c.last_index = index;
        ++c.count;
        c.compact_count += is_compact;
        ++wave_records;
        capture_bytes(8);
        capture_bytes(is_compact ? compact.size() : full.size());
    }

    void flush_waves() {
        if (times.count == 0) {
            return;
        }
        try {
            declarations();
            require(block_index != none, "waveform block index exhaustion",
                    ErrorCode::invalid_argument);
            const auto groups = static_cast<std::uint32_t>((waves.size() + options.group_size - 1) /
                                                           options.group_size);
            previous_dirty.resize(groups, none);
            for (auto& c : waves)
                if (c.kind.type == SignalKind::bits && c.kind.states == 2 && c.kind.width > 1 &&
                    c.kind.width <= 64)
                    c.values.resize(c.count * c.last.size());
            if (options.workers) {
                auto batch = std::make_shared<WaveBatch>();
                batch->options = options;
                batch->waves.resize(waves.size());
                batch->times = std::move(times);
                batch->previous_dirty = previous_dirty;
                for (std::size_t signal = 0; signal < waves.size(); ++signal) {
                    auto& source = waves[signal];
                    auto& captured = batch->waves[signal];
                    captured.kind = source.kind;
                    captured.count = source.count;
                    captured.repeated_header = source.repeated_header;
                    captured.compact_count = source.compact_count;
                    captured.frame = std::move(source.frame);
                    captured.headers = std::move(source.headers);
                    captured.values = std::move(source.values);
                    if (source.count) {
                        previous_dirty[signal / options.group_size] = block_index;
                    }
                    reset_column(source);
                }
                ++block_index;
                wave_records = 0;
                wave_capture_bytes = 0;
                times.clear();
                handoff->submit({4, 0, batch->times.first, batch->times.last, 0}, batch->charge(),
                                [batch] { return batch->encode(); });
            } else {
                WaveEncoder encoder{options, waves, times, previous_dirty};
                auto encoded = encoder.encode();
                std::vector<View> parts{encoded.payload};
                for (const auto& container : encoded.containers) {
                    parts.emplace_back(container);
                }
                section_parts(4, parts, times.first, times.last);
                for (auto group : encoded.dirty) {
                    previous_dirty[group] = block_index;
                }
                ++block_index;
                times.clear();
                wave_records = 0;
                wave_capture_bytes = 0;
                for (auto& column : waves) {
                    reset_column(column);
                }
            }
        } catch (const Error& error) {
            if (error.code() == ErrorCode::io) {
                throw;
            }
            throw Error(ErrorCode::encoding, error.what());
        }
    }
};

const TraceId& Writer::trace_id() const noexcept {
    return impl_->recording;
}

Writer::Writer(const std::string& path, WriterOptions options)
    : impl_(std::make_unique<Impl>(path, options)) {}

std::size_t Writer::string_count() const noexcept {
    return impl_->strings.size();
}

std::string_view Writer::string(Id id) const {
    impl_->key(id);
    return impl_->strings[id];
}

Writer::~Writer() {
    try {
        if (!impl_->closed) {
            close();
        }
    } catch (...) {
    }
}

Meta& Writer::metadata() {
    impl_->alive();
    require(!impl_->meta_written, "metadata has already been written", ErrorCode::invalid_state);
    return impl_->meta;
}

Value Writer::resolve_value(const Value& value) const {
    auto resolved = value;
    while (resolved.tag == Tag::ref) {
        require(resolved.number < impl_->values.size(), "unknown interned value identifier");
        Cursor cursor(view(impl_->values[resolved.number]));
        resolved = decode_value(cursor);
    }
    return resolved;
}

std::size_t Writer::value_count() const {
    return impl_->values.size();
}

Id Writer::intern_value(const Value& value) {
    auto& p = *impl_;
    require(!p.closed, "writer is closed", ErrorCode::invalid_state);
    validate_value(value, p.strings.size(), p.values.size());
    Bytes encoded;
    encode_value(encoded, value);
    std::string key(reinterpret_cast<const char*>(encoded.data()), encoded.size());
    if (auto found = p.interned_values.find(key); found != p.interned_values.end())
        return found->second;
    require(p.values.size() < none, "value identifier exhaustion", ErrorCode::id_exhausted);
    const auto id = static_cast<Id>(p.values.size());
    p.values.push_back(key);
    try {
        p.interned_values.emplace(std::move(key), id);
    } catch (...) {
        p.values.pop_back();
        throw;
    }
    return id;
}

Id Writer::intern(std::string_view value) {
    return impl_->intern(value);
}

std::optional<Id> Writer::intern_with_budget(std::string_view value, std::size_t& remaining) {
    auto& p = *impl_;
    p.alive();
    if (auto i = p.interned.find(value); i != p.interned.end())
        return i->second;
    if (value.size() > remaining)
        return {};
    const auto id = p.intern(value);
    remaining -= value.size();
    return id;
}

Id Writer::add_scope(Id parent, std::string_view name, std::uint16_t type,
                     std::string_view component, std::span<const Attribute> metadata) {
    auto& p = *impl_;
    p.alive();
    p.parent(parent);
    Node n;
    n.parent = parent;
    n.name = intern(name);
    n.type = type;
    n.aux = intern(component);
    for (const auto& attribute : metadata)
        append_attribute(n, attribute.key, attribute.value);
    p.nodes.push_back(std::move(n));
    return static_cast<Id>(p.nodes.size() - 1);
}

std::pair<Id, Id> Writer::add_var(Id parent, std::string_view name, SignalKind kind,
                                  std::uint16_t type, std::uint8_t direction) {
    auto& p = *impl_;
    p.alive();
    p.parent(parent);
    validate_kind(kind);
    p.flush_waves();
    Node n;
    n.kind = Node::variable;
    n.parent = parent;
    n.name = intern(name);
    n.type = type;
    n.direction = direction;
    n.signal = static_cast<Id>(p.waves.size());
    WaveColumn c;
    c.kind = kind;
    c.event = type == 0;
    c.last = default_value(kind);
    c.frame = c.last;
    p.waves.push_back(std::move(c));
    p.nodes.push_back(std::move(n));
    return {static_cast<Id>(p.nodes.size() - 1), static_cast<Id>(p.waves.size() - 1)};
}

SignalKind Writer::signal_kind(Id signal) const {
    require(signal < impl_->waves.size(), "unknown signal", ErrorCode::invalid_argument);
    return impl_->waves[signal].kind;
}

Id Writer::add_alias(Id parent, std::string_view name, Id signal, std::uint16_t type,
                     std::uint8_t direction) {
    auto& p = *impl_;
    p.alive();
    p.parent(parent);
    require(signal < p.waves.size() && p.waves[signal].event == (type == 0), "invalid signal alias",
            ErrorCode::invalid_argument);
    Node n;
    n.kind = Node::variable;
    n.parent = parent;
    n.name = intern(name);
    n.type = type;
    n.direction = direction;
    n.signal = signal;
    n.alias = true;
    p.nodes.push_back(std::move(n));
    return static_cast<Id>(p.nodes.size() - 1);
}

Id Writer::add_generator(Id parent, std::string_view name, std::string_view kind, Id payload_type) {
    auto& p = *impl_;
    p.alive();
    p.parent(parent);
    Node n;
    n.kind = Node::generator;
    n.parent = parent;
    n.name = intern(name);
    n.aux = intern(kind);
    n.payload_type = payload_type;
    p.nodes.push_back(std::move(n));
    return static_cast<Id>(p.nodes.size() - 1);
}

Id Writer::add_enum_table(Id parent, std::string_view name,
                          std::span<const std::pair<Id, Id>> entries) {
    auto& p = *impl_;
    p.alive();
    p.parent(parent);
    for (auto [a, b] : entries) {
        p.key(a);
        p.key(b);
    }
    Node n;
    n.kind = Node::enum_table;
    n.parent = parent;
    n.name = intern(name);
    if (!entries.empty())
        n.ensure_details().entries.assign(entries.begin(), entries.end());
    p.nodes.push_back(std::move(n));
    return static_cast<Id>(p.nodes.size() - 1);
}

void Writer::node_attr(Id node, Id key, const Value& value) {
    auto& p = *impl_;
    p.alive();
    require(node >= p.written_nodes && node < p.nodes.size(), "node is absent or already written",
            ErrorCode::invalid_state);
    append_attribute(p.nodes[node], key, value);
}

void Writer::append_attribute(Node& node, Id key, const Value& value) {
    auto& p = *impl_;
    p.key(key);
    validate_value(value, p.strings.size(), p.values.size());
    if (p.strings[key] == "vtr.default_clock") {
        require(node.kind == Node::scope, "default clock requires a scope");
        const auto map = resolve_value(value);
        require(map.tag == Tag::map, "default clock requires a map");
        Cursor fields(map.payload);
        const auto count = fields.var();
        require(count == 1 || count == 2, "invalid default clock fields");
        std::optional<SignalKind> signal;
        std::string edge;
        for (std::uint64_t i = 0; i < count; ++i) {
            const auto name = string(fields.id());
            const auto field = resolve_value(decode_value(fields));
            if (count == 1) {
                require(name == "generator_id" && field.tag == Tag::u32 &&
                            field.number < p.nodes.size(),
                        "default clock requires a CLOCK generator");
                const auto& generator = p.nodes[field.number];
                require(generator.kind == Node::generator && string(generator.aux) == "CLOCK",
                        "default clock requires a CLOCK generator");
            } else if (name == "signal_id") {
                require(field.tag == Tag::u32, "default clock signal_id must be u32");
                signal = signal_kind(static_cast<Id>(field.number));
            } else {
                require(name == "edge" && (field.tag == Tag::str || field.tag == Tag::text),
                        "default clock requires a signal_id and edge");
                edge = field.tag == Tag::str ? std::string(string(field.literal))
                                            : Cursor(field.payload).string();
                require(edge == "posedge" || edge == "negedge" || edge == "change",
                        "unknown default clock edge");
            }
        }
        if (count == 2) {
            require(signal && !edge.empty(), "default clock requires a signal_id and edge");
            require(signal->type == SignalKind::bits, "default clock requires a bit signal");
            require(edge == "change" || signal->width == 1,
                    "posedge and negedge require a one-bit signal");
        }
    }
    auto& attrs = node.ensure_details().attributes;
    unique_attr(attrs, key);
    attrs.push_back({key, value});
}

void Writer::set_time(Time time) {
    auto& p = *impl_;
    p.alive();
    require(time >= p.now, "waveform time moved backwards", ErrorCode::invalid_argument);
    if (p.waves.empty()) {
        // Endpoints preserve idle time before the first signal declaration.
        if (p.wave_full())
            p.flush_waves();
        p.now = time;
        if (p.times.count == 0 || (p.times.count == 1 && p.times.last != time)) {
            p.times.append_time(time);
            p.capture_bytes(8);
        } else if (p.times.count == 2) {
            p.times.last = time;
        }
        return;
    }
    if (p.wave_full()) {
        p.flush_waves();
    }
    p.now = time;
    if (p.times.count == 0 || p.times.last != time) {
        p.times.append_time(time);
        p.capture_bytes(8);
    }
}

Time Writer::time() const noexcept {
    return impl_->now;
}

void Writer::dump(bool active) {
    auto& p = *impl_;
    p.alive();
    if (p.active != active) {
        p.active = active;
        p.blackout.emplace_back(p.now, active);
    }
}

void Writer::emit(Id signal, std::uint64_t value) {
    impl_->alive();
    impl_->emit_scalar(signal, value);
}

void Writer::emit(std::span<const SignalUpdate> updates) {
    auto& p = *impl_;
    p.alive();
    for (const auto& update : updates) {
        require(update.signal < p.waves.size(), "unknown signal", ErrorCode::invalid_argument);
        const auto kind = p.waves[update.signal].kind;
        require(kind.type == SignalKind::bits && kind.width <= 64,
                "emit requires a vector of at most 64 bits", ErrorCode::invalid_argument);
    }
    for (const auto& update : updates) {
        p.emit_scalar(update.signal, update.value);
    }
}

void Writer::emit_bit(Id signal, std::uint8_t code) {
    if (signal < impl_->waves.size() && impl_->waves[signal].kind.states == 2) {
        require(impl_->waves[signal].kind.width == 1 && code < 2, "invalid bit value",
                ErrorCode::invalid_argument);
        emit(signal, code);
        return;
    }
    auto& p = *impl_;
    require(signal < p.waves.size(), "unknown signal", ErrorCode::invalid_argument);
    auto k = p.waves[signal].kind;
    require(k.type == SignalKind::bits && k.width == 1 && code < k.states, "invalid bit value",
            ErrorCode::invalid_argument);
    p.add_value(signal, View(&code, 1), View(&code, 1), code < 2);
}

void Writer::emit_real(Id signal, double value) {
    auto& p = *impl_;
    require(signal < p.waves.size() && p.waves[signal].kind.type == SignalKind::real,
            "signal is not real", ErrorCode::invalid_argument);
    Bytes b;
    fixed(b, std::bit_cast<std::uint64_t>(value));
    p.add_value(signal, b, {}, false);
}

void Writer::emit_varlen(Id signal, std::span<const std::uint8_t> value) {
    auto& p = *impl_;
    require(signal < p.waves.size() && p.waves[signal].kind.type == SignalKind::varlen,
            "signal is not variable length", ErrorCode::invalid_argument);
    p.add_value(signal, value, {}, false);
}

void Writer::emit_packed(Id signal, std::uint8_t states, std::span<const std::uint8_t> value) {
    auto& p = *impl_;
    require(signal < p.waves.size() && p.waves[signal].kind.type == SignalKind::bits,
            "signal is not a vector", ErrorCode::invalid_argument);
    auto k = p.waves[signal].kind;
    if (states == 2 && k.states == 2) {
        require(value.size() == (std::size_t(k.width) + 7) / 8, "packed signal size mismatch",
                ErrorCode::invalid_argument);
        if (k.width <= 64) {
            std::uint64_t scalar = 0;
            for (std::size_t i = 0; i < value.size(); ++i) {
                scalar |= std::uint64_t(value[i]) << (8 * i);
            }
            p.alive();
            p.emit_scalar(signal, scalar);
        } else if (k.width % 8 && (value.back() >> (k.width % 8))) {
            Bytes masked(value.begin(), value.end());
            masked.back() &= (1U << (k.width % 8)) - 1;
            p.add_value(signal, masked, masked, true);
        } else {
            p.add_value(signal, value, value, true);
        }
        return;
    }
    auto full = repack(value, k.width, states, k.states);
    if (k.states == 2 && k.width <= 64) {
        std::uint64_t scalar = 0;
        for (std::size_t i = 0; i < full.size(); ++i) {
            scalar |= std::uint64_t(full[i]) << (8 * i);
        }
        emit(signal, scalar);
        return;
    }

    bool compact = true;
    auto stride = k.states == 2 ? 1u : k.states == 4 ? 2u : 4u;
    for (std::size_t i = 0; i < k.width; ++i) {
        if (((full[i * stride / 8] >> ((i * stride) % 8)) & ((1u << stride) - 1)) > 1) {
            compact = false;
            break;
        }
    }
    if (compact) {
        auto packed = repack(full, k.width, k.states, 2);
        p.add_value(signal, full, packed, true);
    } else {
        p.add_value(signal, full, {}, false);
    }
}

void Writer::emit_words(Id signal, std::span<const std::uint32_t> words) {
    auto& p = *impl_;
    require(signal < p.waves.size(), "unknown signal", ErrorCode::invalid_argument);
    auto k = p.waves[signal].kind;
    require(k.type == SignalKind::bits && words.size() >= (std::size_t(k.width) + 31) / 32,
            "insufficient vector words", ErrorCode::invalid_argument);
    Bytes bytes((std::size_t(k.width) + 7) / 8);
    for (std::size_t i = 0; i < bytes.size(); ++i) {
        bytes[i] = static_cast<std::uint8_t>(words[i / 4] >> ((i % 4) * 8));
    }
    if (k.width % 8) {
        bytes.back() &= (1u << (k.width % 8)) - 1;
    }
    emit_packed(signal, 2, bytes);
}

void Writer::emit_logic(Id signal, std::string_view value) {
    auto& p = *impl_;
    require(signal < p.waves.size(), "unknown signal", ErrorCode::invalid_argument);
    auto k = p.waves[signal].kind;
    require(k.type == SignalKind::bits && value.size() == k.width, "logic string width mismatch",
            ErrorCode::invalid_argument);
    Bytes bytes((std::size_t(k.width) + 1) / 2);
    for (std::size_t i = 0; i < value.size(); ++i) {
        auto c = value[value.size() - 1 - i];
        if (c >= 'A' && c <= 'Z') {
            c += 32;
        }
        auto code = std::string_view("01xzuwlh-").find(c);
        require(code != std::string_view::npos, "invalid logic character",
                ErrorCode::invalid_argument);
        bytes[i / 2] |= code << ((i % 2) * 4);
    }
    emit_packed(signal, 9, bytes);
}

void Writer::append_section(std::uint32_t kind, std::span<const std::uint8_t> payload, Time begin,
                            Time end, std::uint64_t block_number) {
    auto& p = *impl_;
    require(kind == 5 || kind == 9 || kind == 10, "invalid extension section kind",
            ErrorCode::invalid_argument);
    require((kind == 10) == (block_number == 0), "invalid extension block number",
            ErrorCode::invalid_argument);
    // Schemas contain inline names, so publishing them need not freeze pending nodes.
    p.declarations(kind != 10);
    if (kind == 10) {
        Cursor declarations(payload);
        begin = declarations.var();
        end = declarations.var();
    }
    p.section(kind, payload, begin, end, 0, block_number);
}

void Writer::enqueue_section(std::uint32_t kind, Time begin, Time end, std::uint64_t block_number,
                             std::size_t memory_charge, std::function<Bytes()> encode) {
    auto& p = *impl_;
    p.alive();
    require((kind == 5 || kind == 9) && block_number, "invalid encoded section request",
            ErrorCode::invalid_argument);
    p.declarations();
    if (p.handoff)
        p.handoff->submit({kind, 0, begin, end, block_number}, memory_charge, std::move(encode));
    else
        p.section(kind, encode(), begin, end, 0, block_number);
}

HandoffStats Writer::handoff_stats() const {
    return impl_->handoff ? impl_->handoff->stats() : HandoffStats{};
}

std::pair<std::size_t, std::size_t> Writer::wave_buffer_bytes() const noexcept {
    return {impl_->wave_capture_bytes, impl_->peak_wave_capture_bytes};
}

bool Writer::failed() const noexcept {
    return impl_->handoff && impl_->handoff->failed();
}

void Writer::check_failure() const {
    if (impl_->handoff)
        impl_->handoff->check_failure();
}

void Writer::flush() {
    auto& p = *impl_;
    p.alive();
    p.declarations();
    p.flush_waves();
    if (!p.blackout.empty()) {
        Bytes b;
        put(b, p.blackout.size());
        Time prev = 0;
        for (auto [t, active] : p.blackout) {
            b.push_back(active);
            put(b, t - prev);
            prev = t;
        }
        p.section(6, b);
        p.blackout.clear();
    }
    if (p.handoff)
        p.handoff->drain();
}

void Writer::abandon() noexcept {
    auto& p = *impl_;
    p.incomplete = true;
    p.closed = true;
    if (p.handoff) {
        p.handoff->stop();
    }
    if (p.file) {
        std::fclose(p.file);
        p.file = nullptr;
    }
}

void Writer::mark_incomplete() {
    impl_->incomplete = true;
}

void Writer::close_complete() {
    impl_->incomplete = false;
    try {
        close();
    } catch (...) {
        impl_->incomplete = true;
        throw;
    }
}

void Writer::close_incomplete() {
    impl_->incomplete = true;
    close();
}

void Writer::close() {
    auto& p = *impl_;
    if (p.closed) {
        return;
    }
    flush();
    if (p.handoff)
        p.handoff->stop();
    Bytes dir;
    require(p.directory.size() <= (dir.max_size() - 16) / 48, "directory size overflow");
    dir.reserve(16 + 48 * p.directory.size());
    fixed<std::uint64_t>(dir, p.directory.size());
    fixed<std::uint64_t>(dir, 0);
    for (auto& s : p.directory) {
        fixed(dir, s.kind);
        fixed(dir, s.flags);
        fixed(dir, s.offset);
        fixed(dir, s.length);
        fixed(dir, s.aux0);
        fixed(dir, s.aux1);
        fixed(dir, s.block_number);
    }
    auto directory_offset = p.offset;
    std::array<View, 1> parts{dir};
    p.write_section(7, parts, 0, 0, p.incomplete ? 2 : 0);
    Bytes end;
    fixed(end, directory_offset);
    fixed(end, p.offset + 24);
    append(end, trailer);
    p.write(end);
    auto result = std::fclose(p.file);
    p.file = nullptr;
    p.closed = true;
    require(result == 0, "VTR close failed", ErrorCode::io);
}
} // namespace vtr::detail::wire
