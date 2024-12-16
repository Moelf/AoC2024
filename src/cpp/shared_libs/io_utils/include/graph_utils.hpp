#pragma once

#include <vector>
#include <string>

namespace graph_utils {

    using namespace std;

    template<typename T>
    inline bool isInBound(int r, int c, const vector<vector<T>>& map) {
        return r >= 0 && r < map.size() && c >= 0 && c < map.front().size();
    }

    inline bool isInBound(int r, int c, const vector<string> &map) {
        return r >= 0 && r < map.size() && c >= 0 && c < map.front().size();
    }

    template<typename T1, typename T2>
    struct PairHash {
        std::size_t operator()(const std::pair<T1, T2>& p) const {
            std::size_t h1 = std::hash<T1>{}(p.first);
            std::size_t h2 = std::hash<T2>{}(p.second);

            // boost::hash_combine
            h1 ^= h2 + 0x9e3779b9 + (h1 << 6) + (h1 >> 2);
            return h1;
        }
    };

    inline bool defaultPredicate(const pair<int, int>& value, const pair<int, int> & neighbor) {
        return true;
    }

    template<typename BinaryPredicate = decltype(defaultPredicate)>
    vector<pair<int, int>> neighbors(const pair<int, int>& coord, const vector<string>& map, BinaryPredicate pred = defaultPredicate);

    template<typename DataType>
    void printMap(const vector<vector<DataType>>& map);

}

#include "graph_utils_impl.inl"