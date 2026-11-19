#pragma once
#include "engine/transactions.h"
#include "format.h"

namespace vtr::detail::engine::scalar_page {
namespace d = vtr::detail::wire::detail;

template <class Local>
inline Bytes encode(const Types& types, TypeId type, std::span<const Transaction* const> rows,
                    Local&& local, std::vector<std::uint64_t>& values) {
    const auto payload = *types[type].fixed_size;
    const auto count = rows.size();
    const auto columns = 6 + payload / 8;
    d::require(count <= values.max_size() / columns, "scalar page size overflow");
    values.resize(count * columns);
    for (std::size_t i = 0; i < count; ++i) {
        const auto& tx = *rows[i];
        d::require(tx.payload.size() == payload, "scalar payload size mismatch");
        values[i] = i ? tx.id - rows[i - 1]->id : tx.id;
        values[count + i] = local(tx.generator);
        values[2 * count + i] = i ? d::zig(tx.begin - rows[i - 1]->begin) : tx.begin;
        values[3 * count + i] = tx.end - tx.begin;
        values[4 * count + i] = tx.parent;
        values[5 * count + i] = (tx.span_kind << 4) | tx.status;
        for (std::size_t n = 0; n < payload / 8; ++n) {
            values[(6 + n) * count + i] =
                d::load<std::uint64_t>(View(tx.payload).subspan(n * 8, 8));
        }
    }
    Bytes out;
    out.reserve(9 + columns + count * columns);
    out.push_back(2);
    d::fixed(out, type);
    d::fixed(out, std::uint32_t(count));
    for (std::size_t c = 0; c < columns; ++c) {
        auto* column = values.data() + c * count;
        std::uint64_t used = 0;
        for (std::size_t i = 0; i < count; ++i) {
            used |= column[i];
        }
        auto width = unsigned((64 - std::countl_zero(used) + 7) / 8);
        bool relative = false;
        if (c >= 6 && width > 1) {
            std::uint64_t differences = 0;
            for (std::size_t i = 0; i < count; ++i)
                differences |= d::zig(column[i] - rows[i]->id);
            auto bytes = unsigned((64 - std::countl_zero(differences) + 7) / 8);
            if (bytes < width) {
                relative = true;
                width = bytes;
                for (std::size_t i = 0; i < count; ++i)
                    column[i] = d::zig(column[i] - rows[i]->id);
            }
        }
        if (c >= 6 && !relative && used && used < 16) {
            const auto bits = used < 2 ? 1u : used < 4 ? 2u : 4u;
            out.push_back(9 + std::countr_zero(bits));
            auto pack = [&]<unsigned Bits>() {
                constexpr unsigned per_byte = 8 / Bits;
                const auto offset = out.size();
                out.resize(offset + (count + per_byte - 1) / per_byte);
                std::size_t row = 0;
                for (; count - row >= per_byte; row += per_byte) {
                    unsigned byte = 0;
                    for (unsigned i = 0; i < per_byte; ++i)
                        byte |= unsigned(column[row + i]) << (i * Bits);
                    out[offset + row / per_byte] = static_cast<std::uint8_t>(byte);
                }
                for (unsigned i = 0; row + i < count; ++i)
                    out.back() |= static_cast<std::uint8_t>(column[row + i] << (i * Bits));
            };
            if (bits == 1)
                pack.template operator()<1>();
            else if (bits == 2)
                pack.template operator()<2>();
            else
                pack.template operator()<4>();
            continue;
        }
        out.push_back(width | (relative ? 16 : 0));
        auto at = out.size();
        out.resize(at + width * count);
        for (unsigned byte = 0; byte < width; ++byte) {
            for (std::size_t i = 0; i < count; ++i) {
                out[at + byte * count + i] = column[i] >> (byte * 8);
            }
        }
    }
    return out;
}

struct Plane {
    View bytes;
    unsigned width;
    bool relative;

    std::uint64_t value(std::size_t count, std::size_t row) const {
        if (!width)
            return 0;
        if (width > 8) {
            const auto log_bits = width - 9;
            const auto bits = 1u << log_bits;
            const auto index = row << log_bits;
            return (bytes[index >> 3] >> (index & 7)) & ((1u << bits) - 1);
        }
        const auto* p = bytes.data() + row;
        if (width == 1)
            return *p;
        std::uint64_t value = p[0] | std::uint64_t(p[count]) << 8;
        for (unsigned byte = 2; byte < width; ++byte)
            value |= std::uint64_t(p[byte * count]) << (byte * 8);
        return value;
    }

    void unpack(std::span<std::uint64_t> out, std::size_t count, std::size_t start) const {
        if (!width) {
            std::fill(out.begin(), out.end(), 0);
            return;
        }
        std::copy_n(bytes.data() + start, out.size(), out.begin());
        for (unsigned byte = 1; byte < width; ++byte) {
            auto plane = bytes.data() + byte * count + start;
            for (std::size_t i = 0; i < out.size(); ++i)
                out[i] |= std::uint64_t(plane[i]) << (byte * 8);
        }
    }
};

inline Plane read_plane(d::Cursor& in, std::size_t column, std::size_t count) {
    auto descriptor = in.byte();
    bool relative = column >= 6 && (descriptor & 16);
    unsigned width = relative ? descriptor ^ 16 : descriptor;
    if (column >= 6 && !relative && width >= 9 && width <= 11) {
        const auto per_byte = 8u >> (width - 9);
        auto data = in.take(count / per_byte + (count % per_byte != 0));
        auto tail_bits = (count % per_byte) << (width - 9);
        d::require((!tail_bits || !(data.back() >> tail_bits)) &&
                       std::any_of(data.begin(), data.end(), [](auto b) { return b != 0; }),
                   "invalid packed scalar column");
        return {data, width, false};
    }
    d::require(width <= 8, "invalid scalar column width");
    d::require(!width || count <= in.data.size() / width, "truncated scalar plane");
    auto data = in.take(std::size_t(width) * count);
    d::require(!width || std::any_of(data.end() - count, data.end(), [](auto b) { return b != 0; }),
               "noncanonical scalar column width");
    return {data, width, relative};
}

inline Timestamp begin_time(std::size_t row, Timestamp previous, std::uint64_t encoded) {
    return row ? previous + d::unzig(encoded) : encoded;
}

template <bool Selective = false, class Visit>
bool decode(View raw, const Types& types, const Generators& generators,
            std::span<const GeneratorId> ids, std::uint64_t expected, std::size_t limit,
            Visit&& visit, std::optional<TransactionQuery> query = {},
            std::optional<TypeId> common_type = {}) {
    d::Cursor in(raw);
    d::require(in.byte() == 2, "invalid scalar page version");
    auto type = in.fixed<TypeId>(), count = in.fixed<std::uint32_t>();
    const auto& schema = types[type];
    d::require(count && count == expected && schema.unsigned_words && schema.fixed_size &&
                   *schema.fixed_size <= 2048 && *schema.fixed_size <= limit,
               "invalid scalar page schema/count");
    auto payload = *schema.fixed_size, columns = 6 + payload / 8;
    d::require(count <= raw.size(), "invalid scalar page row count");

    std::vector<Plane> planes;
    planes.reserve(columns);
    for (std::size_t c = 0; c < columns; ++c) {
        planes.push_back(read_plane(in, c, count));
    }
    in.done();
    auto value = [&](std::size_t c, std::size_t row) { return planes[c].value(count, row); };
    Transaction tx;
    tx.payload.resize(payload);
    constexpr std::size_t batch = 128;
    std::array<std::array<std::uint64_t, batch>, 6> header;
    for (std::size_t start = 0; start < count; start += batch) {
        const auto n = std::min(batch, count - start);
        for (std::size_t c = 0; c < header.size(); ++c)
            planes[c].unpack(std::span(header[c]).first(n), count, start);
        for (std::size_t j = 0; j < n; ++j) {
            auto i = start + j;
            auto distance = header[0][j];
            d::require(distance && distance <= UINT64_MAX - tx.id, "invalid scalar ID delta");
            tx.id += distance;
            auto gen = header[1][j];
            d::require(gen < ids.size(), "invalid scalar local generator");
            tx.generator = ids[gen];
            if (common_type != type) {
                const auto& generator = generators[tx.generator];
                d::require(generator.kind == RecordKind::ordinary && generator.payload_type == type,
                           "scalar generator schema mismatch");
            }
            tx.begin = begin_time(i, tx.begin, header[2][j]);
            auto duration = header[3][j];
            d::require(duration <= UINT64_MAX - tx.begin, "scalar interval overflows");
            tx.end = tx.begin + duration;
            tx.parent = header[4][j];
            auto classification = header[5][j];
            d::require(classification <= 255, "scalar classification overflows");
            tx.status = classification & 15;
            tx.span_kind = classification >> 4;
            // Unsigned planes are validated as columns, independently of row materialization.
            const bool selected = !Selective || query->matches_owner(tx);
            if (selected) {
                for (std::size_t c = 6; c < columns; ++c) {
                    auto word = value(c, i);
                    if (planes[c].relative)
                        word = tx.id + d::unzig(word);
                    auto* output = tx.payload.data() + (c - 6) * sizeof(word);
                    if constexpr (std::endian::native == std::endian::little) {
                        std::memcpy(output, &word, sizeof(word));
                    } else {
                        for (unsigned byte = 0; byte < sizeof(word); ++byte)
                            output[byte] = static_cast<std::uint8_t>(word >> (byte * 8));
                    }
                }
            }
            if (!visit(tx, selected))
                return false;
        }
    }
    return true;
}
} // namespace vtr::detail::engine::scalar_page
