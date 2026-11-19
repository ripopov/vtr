#include "payload.h"
#include "scalar_page.h"
#include <iostream>
using namespace vtr::detail::engine;
namespace d = vtr::detail::wire::detail;

void check(bool ok) {
    if (!ok) {
        throw std::runtime_error("scalar page invariant failed");
    }
}

template <class F> void rejects(F&& f) {
    bool failed = false;
    try {
        f();
    } catch (const vtr::detail::wire::Error&) {
        failed = true;
    }
    check(failed);
}

int main(int argc, char** argv) {
    try {
        Types types;
        auto type = types.array(9, 3);
        Generators generators;
        generators.declare({4, RecordKind::ordinary, type});
        generators.declare({9, RecordKind::ordinary, type});
        std::vector<Transaction> rows;
        for (std::uint64_t i = 0; i < 2000; ++i) {
            Transaction tx;
            tx.id = i * 2 + 1;
            tx.generator = i % 2 ? 4 : 9;
            tx.begin = (i * 117) % 9000;
            tx.end = tx.begin + i % 99;
            tx.parent = i ? 1 : 0;
            tx.status = i % 5;
            tx.span_kind = i % 6;
            tx.payload = capture(std::array<std::uint64_t, 3>{i, i % 19, i % 3 ? 0 : UINT64_MAX});
            rows.push_back(std::move(tx));
        }
        for (auto codec : {vtr::detail::wire::Codec::stored, vtr::detail::wire::Codec::lz4,
                           vtr::detail::wire::Codec::zstd}) {
            auto block = encode_transaction_block(7, types, generators, rows, {}, {4096, codec});
            TransactionBlockView view(block, types, generators);
            view.validate();
            unsigned n = 0;
            view.transactions({}, [&](const auto& tx) {
                const auto& expected = rows.at(n++);
                check(tx.id == expected.id && tx.payload == expected.payload &&
                      tx.parent == expected.parent && tx.end == expected.end &&
                      tx.status == expected.status && tx.span_kind == expected.span_kind);
                return true;
            });
            check(n == rows.size());
            if (argc == 2 && unsigned(codec) == std::stoul(argv[1])) {
                for (auto b : block) {
                    std::cout << "0123456789abcdef"[b >> 4] << "0123456789abcdef"[b & 15];
                }
                std::cout << '\n';
                return 0;
            }
        }
        std::vector<const Transaction*> pointers{&rows[0], &rows[1]};
        std::vector<std::uint64_t> values;
        auto raw = scalar_page::encode(
            types, type, pointers, [](auto g) { return g == 4 ? 0 : 1; }, values);
        const std::array<GeneratorId, 2> ids{4, 9};
        const auto valid_block =
            encode_transaction_block(8, types, generators, std::span(rows).first(2), {},
                                     {4096, vtr::detail::wire::Codec::stored});
        TransactionBlockView valid_view(valid_block, types, generators);
        const auto& page = valid_view.pages().front();
        const auto blob = valid_block.size() - page.blob_length;
        d::Cursor frame(View(valid_block).subspan(blob));
        frame.byte();
        frame.var();
        d::Cursor columns(frame.data);
        columns.byte();
        columns.fixed<TypeId>();
        const auto count = columns.fixed<std::uint32_t>();
        std::array<std::size_t, 6> offsets{};
        for (auto& offset : offsets) {
            const auto width = columns.byte();
            const auto plane = columns.take(width * count);
            check(width == 1);
            offset = plane.data() - valid_block.data();
        }
        for (const auto [column, value] :
             {std::pair{0u, 0u}, std::pair{4u, 1u}, std::pair{5u, 5u}, std::pair{5u, 0x60u}}) {
            auto malformed = valid_block;
            malformed[offsets[column]] = value;
            TransactionBlockView view(malformed, types, generators);
            std::size_t delivered = 0;
            auto visit = [&](const auto&) {
                ++delivered;
                return true;
            };
            rejects([&] { view.transactions({.generator = 9}, visit); });
            check(delivered == 0);
            rejects([&] { view.lookup_ids(std::array<RecordId, 1>{1}, false, false, visit); });
            check(delivered == 0);
            rejects([&] { view.validate(); });
        }
        auto decode = [&](View bytes, std::size_t count = 2, std::size_t limit = 64 << 20) {
            return scalar_page::decode(bytes, types, generators, ids, count, limit,
                                       [](const auto&, bool) { return true; });
        };
        check(decode(raw));
        for (std::size_t n = 0; n < raw.size(); ++n) {
            rejects([&] { decode(View(raw).first(n)); });
        }
        auto bad = raw;
        bad[9] = 9;
        rejects([&] { decode(bad); });
        rejects([&] { decode(raw, 3); });
        rejects([&] { decode(raw, 2, 8); });
        bad = raw;
        bad.push_back(0);
        rejects([&] { decode(bad); });
        std::cout << "scalar pages preserve boundaries, typed fields and "
                     "malformed-input checks\n";
    } catch (const std::exception& e) {
        std::cerr << e.what() << '\n';
        return 1;
    }
}
