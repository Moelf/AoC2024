#include "io_utils.hpp"
#include "graph_utils.hpp"

#include <numeric>
#include <unordered_set>
#include <vector>
#include <queue>

using namespace std;

struct Side {
    int r; int c;
    int type{-1};

    bool operator==(const Side& other) const {
        return r == other.r && c == other.c && type == other.type;
    }
};

struct SideHash {
    std::size_t operator()(const Side& p) const {
        std::size_t h1 = std::hash<int>{}(p.r);
        std::size_t h2 = std::hash<int>{}(p.c);
        std::size_t h3 = std::hash<int>{}(p.type);

        // Combine hashes
        h1 ^= h2 + 0x9e3779b9 + (h1 << 6) + (h1 >> 2);
        h1 ^= h3 + 0x9e3779b9 + (h1 << 6) + (h1 >> 2);
        return h1;
    }
};

typedef unordered_set<pair<int, int>, graph_utils::PairHash<int, int>> CoordSet;

struct Region {

    CoordSet coords{};
    char value;
    int score{0};

    int numAdjacent(int r, int c) const {
        int value{0};
        value += coords.contains(make_pair(r + 1, c)) ? 0 : 1;
        value += coords.contains(make_pair(r - 1, c)) ? 0 : 1;
        value += coords.contains(make_pair(r, c + 1)) ? 0 : 1;
        value += coords.contains(make_pair(r, c - 1)) ? 0 : 1;

        return value;
    }

    int getScore() const {

        int border{0};
        for (const auto & coord : coords) {
            border += numAdjacent(coord.first, coord.second);
        }
        return border * coords.size();
    }

    int getP2Score() const {
        unordered_set<Side, SideHash> side_set;
        for (const auto & coord : coords) {
            if (!coords.contains(make_pair(coord.first + 1, coord.second))) {
                side_set.insert(Side{coord.first, coord.second, 0});
            }
            if (!coords.contains(make_pair(coord.first - 1, coord.second))) {
                side_set.insert(Side{coord.first, coord.second, 1});
            }
            if (!coords.contains(make_pair(coord.first, coord.second + 1))) {
                side_set.insert(Side{coord.first, coord.second, 2});
            }
            if (!coords.contains(make_pair(coord.first, coord.second - 1))) {
                side_set.insert(Side{coord.first, coord.second, 3});
            }
        }

        int side_count{0};
        for (auto iter = side_set.begin(); iter != side_set.end();) {
            if (iter->type < 2) {
                int r = iter->r; int c = iter->c;
                auto next_iter = side_set.find({r, ++c, iter->type});
                while (next_iter != side_set.end()) {
                    next_iter = side_set.erase(next_iter);
                    next_iter = side_set.find({r, ++c, iter->type});
                }

                r = iter->r; c = iter->c;
                next_iter = side_set.find({r, --c, iter->type});
                while (next_iter != side_set.end()) {
                    next_iter = side_set.erase(next_iter);
                    next_iter = side_set.find({r, --c, iter->type});
                }
                iter = side_set.erase(iter);
                side_count++;
            } else {
                int r = iter->r; int c = iter->c;
                auto next_iter = side_set.find({++r, c, iter->type});
                while (next_iter != side_set.end()) {
                    next_iter = side_set.erase(next_iter);
                    next_iter = side_set.find({++r, c, iter->type});
                }


                r = iter->r; c = iter->c;

                next_iter = side_set.find({--r, c, iter->type});
                while (next_iter != side_set.end()) {
                    next_iter = side_set.erase(next_iter);
                    next_iter = side_set.find({--r, c, iter->type});
                }
                iter = side_set.erase(iter);
                side_count++;
            }
        }

        return side_count * coords.size();
    }
};

void graphSearch(
    const vector<string>& map,
    CoordSet& visited_set,
    vector<Region>& regions,
    int start_r, int start_c
) {
    if (visited_set.contains(make_pair(start_r, start_c))) {
        return;
    }

    Region curr_region{};
    curr_region.value = map[start_r][start_c];

    queue<pair<int, int>> candidates;
    candidates.push(make_pair(start_r, start_c));
    auto func = [&map](const pair<int, int>& p, const pair<int, int>& q) {
        return map[p.first][p.second] == map[q.first][q.second];
    };

    unordered_set<pair<int, int>, graph_utils::PairHash<int, int>> queue_set{};
    
    while (!candidates.empty()) {
        const auto curr = candidates.front();
        visited_set.insert(curr);
        curr_region.coords.insert(curr);
        queue_set.erase(curr);

        const auto & neighbors = graph_utils::neighbors(curr, map, func);

        for (const auto & new_node : neighbors) {
            if (!visited_set.contains(new_node) && !queue_set.contains(new_node)) {
                candidates.push(new_node);
                queue_set.insert(new_node);
            }
        }
        candidates.pop();
    }
    regions.push_back(curr_region);
}

vector<Region> part1(const vector<string>& map) {
    vector<Region> regions;
    CoordSet visited_nodes{};
    for (int r_idx = 0; r_idx < map.size(); r_idx++) {
        for (int c_idx = 0; c_idx < map.front().size(); c_idx++) {
            graphSearch(map, visited_nodes, regions, r_idx, c_idx);
        }
    }
    return regions;
}

int main(int argc, char** argv) {
    std::string filename(argv[1]);
    const auto parsed_file = io_utils::parseInputFile(std::filesystem::path(filename));

    const auto & regions = part1(parsed_file);
    size_t p1_score {0};
    p1_score = std::accumulate(regions.begin(), regions.end(), 0, [](int l, const Region& r){ return l + r.getScore();});
    std::cout << p1_score << std::endl;

    size_t p2_score {0};
    p2_score = std::accumulate(regions.begin(), regions.end(), 0, [](int l, const Region& r){ return l + r.getP2Score();});
    std::cout << p2_score << std::endl;

    return 0;
}
