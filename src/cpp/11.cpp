#include "io_utils.hpp"
#include <vector>
#include <unordered_map>
#include <list>

using namespace std;

struct PairHash {
    std::size_t operator()(const std::pair<std::string, time_t>& p) const {
        std::size_t h1 = std::hash<std::string>{}(p.first);
        std::size_t h2 = std::hash<time_t>{}(p.second);

        // boost::hash_combine
        h1 ^= h2 + 0x9e3779b9 + (h1 << 6) + (h1 >> 2);
        return h1;
    }
};

typedef unordered_map<pair<string, time_t>, size_t, PairHash> DPTable;

size_t solveDP(unordered_map<pair<string, time_t>, size_t, PairHash>& dp, const string & l_key, time_t ts) {
    auto input_pair = make_pair(l_key, ts);
    if (ts == 0) {
        return 1;
    }

    if (dp.find(input_pair) != dp.end()) {
        return dp.find(input_pair)->second;
    } else {
        // Not in here
        size_t value{};
        if (l_key == "0") {
            value = solveDP(dp, "1", ts - 1);
        } else if (l_key.size() % 2 == 0) {
            string first_half = l_key.substr(0, l_key.size() / 2);
            auto first_non_zero = l_key.find_first_not_of('0', l_key.size() / 2);
            string second_half;
            if (first_non_zero == string::npos) {
                second_half = string("0");
            } else {
                second_half = l_key.substr(first_non_zero);
            }
            value = solveDP(dp, first_half, ts - 1) + solveDP(dp, second_half, ts - 1);
        } else {
            value = solveDP(dp, to_string(stoull(l_key) * 2024), ts - 1);
        }

        dp[make_pair(l_key, ts)] = value;
        return value;
    }
}

int main(int argc, char** argv) {
    std::string filename(argv[1]);
    const auto parsed_file = io_utils::parseInputFile(std::filesystem::path(filename));

    vector<int> inputs = io_utils::splitStringIntoNumbers(parsed_file.front(), ' ');
    list<string> states{};
    for (const auto & v : inputs) {
        states.push_back(to_string(v));
    }
    
    DPTable table{};
    size_t p1{0};
    for (const auto & num : states) {
        p1 += solveDP(table, num, 25);
    }

    size_t result{0};
    for (const auto & num : states) {
        result += solveDP(table, num, 75);
    }
    std::cout << p1 << "\n" << result << std::endl;

    return 0;
}
