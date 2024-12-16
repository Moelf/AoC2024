#pragma once

#include <iostream>

#include "graph_utils.hpp"

namespace graph_utils {

    template<typename BinaryPredicate>
    vector<pair<int, int>> neighbors(
        const pair<int, int>& coord,
        const vector<string>& map,
        BinaryPredicate pred
    ) {
        vector<pair<int, int>> result{};
        
        auto up = make_pair(coord.first - 1, coord.second);
        if (isInBound(up.first, up.second, map) && pred(up, coord)) {
            result.push_back(up);
        }

        auto left = make_pair(coord.first, coord.second - 1);
        if (isInBound(left.first, left.second, map) && pred(left, coord)) {
            result.push_back(left);
        }

        auto right = make_pair(coord.first, coord.second + 1);
        if (isInBound(right.first, right.second, map) && pred(right, coord)) {
            result.push_back(right);
        }

        auto down = make_pair(coord.first + 1, coord.second);
        if (isInBound(down.first, down.second, map) && pred(down, coord)) {
            result.push_back(down);
        }

        return result;
    }

    template<typename DataType>
    void printMap(const vector<vector<DataType>>& map) {
        for (const auto & r : map) {
            for (const auto & l : r) {
                std::cout << l;
            }
            std::cout << std::endl;
        }
    }
}