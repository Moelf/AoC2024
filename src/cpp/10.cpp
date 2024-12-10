#include "io_utils.hpp"
#include <vector>
#include <unordered_map>
#include <unordered_set>
#include <queue>

using namespace std;

namespace {
    void printReachabilityMap(const vector<vector<unordered_set<int>>>& rm) {
        for (const auto & l : rm) {
            for (const auto & r : l) {
                std::cout << r.size();
            }
            std::cout << std::endl;
        }
    }

    void printReachabilityWithCount(const vector<vector<unordered_map<int, int>>>& rm, int key) {
        for (const auto & l : rm) {
            for (const auto & r : l) {
                int value{0};
                auto iter = r.find(key);
                if (iter != r.end()) {
                    value = iter->second;
                }
                std::cout << value;
            }
            std::cout << std::endl;
        }
    }

    int p1_score(const vector<vector<unordered_set<int>>>& rm, const vector<pair<int, int>>& starts) {
        int score{0};
        for (const auto & coord : starts) {
            score += rm[coord.first][coord.second].size();
        }
        return score;
    }

    int p2_score(const vector<vector<unordered_map<int, int>>>& rm, const vector<pair<int, int>>& starts) {
        int score{0};
        for (const auto & coord : starts) {
            for (const auto & [_, v] : rm[coord.first][coord.second]) {
                score += v;
            }
        }
        return score;
    }

    bool isInBound(int r, int c, const vector<string>& map) {
        return r >= 0 && r < map.size() && c >= 0 && c < map.front().size();
    }
}

vector<pair<int, int>> neighbors(pair<int, int>& coord, const vector<string>& map) {
    vector<pair<int, int>> result{};
    auto val = map[coord.first][coord.second];

    auto up = make_pair(coord.first - 1, coord.second);
    if (isInBound(up.first, up.second, map) && val - 1 == map[up.first][up.second]) {
        result.push_back(up);
    }

    auto left = make_pair(coord.first, coord.second - 1);
    if (isInBound(left.first, left.second, map) && val - 1 == map[left.first][left.second]) {
        result.push_back(left);
    }

    auto right = make_pair(coord.first, coord.second + 1);
    if (isInBound(right.first, right.second, map) && val - 1 == map[right.first][right.second]) {
        result.push_back(right);
    }

    auto down = make_pair(coord.first + 1, coord.second);
    if (isInBound(down.first, down.second, map) && val - 1 == map[down.first][down.second]) {
        result.push_back(down);
    }

    return result;
}

void march(
    int r, int c, int key,
    const vector<string>& map,
    vector<vector<unordered_set<int>>>& reachability
) {
    queue<pair<int, int>> candidates;
    candidates.push(make_pair(r, c));
    while (!candidates.empty()) {
        // They has to be in bound, since we check for them when we add in.
        auto coord = candidates.front();

        reachability[coord.first][coord.second].insert(key);
        auto next_nodes = neighbors(coord, map);
        for (const auto & p : next_nodes) {
            candidates.push(p);
        }
        candidates.pop();
    }
}

struct ChildParentPair {
    pair<int, int> curr{};
    pair<int, int> parent{};
};

void p2march(
    int r, int c, int key,
    const vector<string>& map,
    vector<vector<unordered_map<int, int>>>& reachability_count
) {
    queue<ChildParentPair> candidates;
    ChildParentPair start{};
    start.curr = make_pair(r, c);
    start.parent = make_pair(-1, -1);
    candidates.push(start);

    while (!candidates.empty()) {
        auto coord = candidates.front();
        candidates.pop();

        int parent_key_value;
        if (coord.parent.first == -1) {
            parent_key_value = 1;
        } else {
            parent_key_value = reachability_count[coord.parent.first][coord.parent.second][key];
        }

        bool already_visited = reachability_count[coord.curr.first][coord.curr.second][key] != 0;
        reachability_count[coord.curr.first][coord.curr.second][key] += parent_key_value;

        if (already_visited) {
            continue;
        }

        auto next_nodes = neighbors(coord.curr, map);
        for (const auto & p : next_nodes) {
            candidates.push(
                {p, make_pair(coord.curr.first, coord.curr.second)}
            );
        }
    }
}

int main(int argc, char** argv) {
    std::string filename(argv[1]);
    const auto parsed_file = io_utils::parseInputFile(std::filesystem::path(filename));

    unordered_map<int, pair<int, int>> destinations{};
    vector<pair<int, int>> starts{};
    int key{0};
    for (int r_idx = 0; r_idx < parsed_file.size(); r_idx++) {
        for (int c_idx = 0; c_idx < parsed_file.front().size(); c_idx++) {
            auto val = parsed_file[r_idx][c_idx];
            if (val == '9') {
                destinations[key++] = make_pair(r_idx, c_idx);
            } else if (val == '0') {
                starts.push_back(make_pair(r_idx, c_idx));
            }
        }
    }

    vector<vector<unordered_set<int>>> reachability_map(parsed_file.size(), vector<unordered_set<int>>(parsed_file.front().size()));
    for (const auto & [key, coord] : destinations) {
        march(coord.first, coord.second, key, parsed_file, reachability_map);
    }
    std::cout << p1_score(reachability_map, starts) << std::endl;
    
    // p2
    vector<vector<unordered_map<int, int>>> reachability_count(parsed_file.size(), vector<unordered_map<int, int>>(parsed_file.front().size()));

    for (const auto & [key, coord] : destinations) {
        p2march(coord.first, coord.second, key, parsed_file, reachability_count);
    }
    std::cout << p2_score(reachability_count, starts) << std::endl;

    return 0;
}