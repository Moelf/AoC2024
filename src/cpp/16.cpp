#include "io_utils.hpp"

#include <vector>
#include <queue>
#include <unordered_set>

#include <Eigen/Dense>

using namespace std;

struct State {
    Eigen::Vector2i coord;
    Eigen::Vector2i dir;

    bool operator==(const State& other) const {
        return other.coord == coord && other.dir == dir;
    }
};

struct CoordHash {
    std::size_t operator()(const Eigen::Vector2i& p) const {
        std::size_t h1 = std::hash<int>{}(p.x());
        std::size_t h2 = std::hash<int>{}(p.y());

        // Combine hashes
        h1 ^= h2 + 0x9e3779b9 + (h1 << 6) + (h1 >> 2);
        return h1;
    }
};

struct StateHash {
    std::size_t operator()(const State& p) const {
        std::size_t h1 = std::hash<int>{}(p.coord.x());
        std::size_t h2 = std::hash<int>{}(p.coord.y());
        std::size_t h3 = std::hash<int>{}(p.dir.x());
        std::size_t h4 = std::hash<int>{}(p.dir.y());

        // Combine hashes
        h1 ^= h2 + 0x9e3779b9 + (h1 << 6) + (h1 >> 2);
        h1 ^= h3 + 0x9e3779b9 + (h1 << 6) + (h1 >> 2);
        h1 ^= h4 + 0x9e3779b9 + (h1 << 6) + (h1 >> 2);
        return h1;
    }
};

int heuristic(const State& state, const Eigen::Vector2i& end) {
    auto diff = state.coord - end;
    int cost = diff.array().abs().sum();

    if ((diff.array().abs() > 0).all()) {
        cost += 1000;
    }

    return cost;
}

vector<pair<State, int>> getNeighbors(const State& state, const vector<string>& map) {
    vector<pair<State, int>> result;

    if (abs(state.dir.x()) == 1) {
        result.emplace_back(make_pair(State{state.coord, Eigen::Vector2i{0, 1}}, 1000));
        result.emplace_back(make_pair(State{state.coord, Eigen::Vector2i{0, -1}}, 1000));
    }

    if (abs(state.dir.y()) == 1) {
        result.emplace_back(make_pair(State{state.coord, Eigen::Vector2i{1, 0}}, 1000));
        result.emplace_back(make_pair(State{state.coord, Eigen::Vector2i{-1, 0}}, 1000));
    }

    auto next_coord = state.coord + state.dir;
    if (map[next_coord.x()][next_coord.y()] != '#') {
        result.emplace_back(make_pair(State{next_coord, state.dir}, 1));
    }

    return result;
}

int part1(const vector<string>& map) {
    State start;
    start.coord << map.size() - 2, 1;
    start.dir << 0, 1; // Facing east
    Eigen::Vector2i end;
    end << 1, map.front().size() - 2;

    unordered_map<State, int, StateHash> gScore; // Known cost from start to State
    gScore[start] = 0;
    unordered_map<State, int, StateHash> fScore;
    fScore[start] = 0;

    auto pq_hash = [&fScore](const State& l, const State& r) {
        return fScore[l] < fScore[r];
    };

    deque<State> openSet{};
    openSet.push_back(start);
    unordered_set<State, StateHash> openSetUnique;
    openSetUnique.insert(start);

    while (!openSet.empty()) {
        auto next_state = openSet.front();

        if ((next_state.coord - end).norm() == 0) {
            return gScore[next_state];
        }

        openSet.pop_front();
        openSetUnique.erase(next_state);

        auto next_states = getNeighbors(next_state, map);
        for (const auto & [neighbor, transition_cost] : next_states) {
            int new_path_score = gScore[next_state] + transition_cost;
            
            auto gScore_state_iter = gScore.find(neighbor);
            if (gScore_state_iter == gScore.end() || new_path_score < gScore_state_iter->second) {
                gScore[neighbor] = new_path_score;
                fScore[neighbor] = new_path_score + heuristic(neighbor, end);

                if (!openSetUnique.contains(neighbor)) {
                    openSet.push_back(neighbor);
                    openSetUnique.insert(neighbor);
                }
            }
        }
        sort(openSet.begin(), openSet.end(), pq_hash);
    }

    std::cout << "Couldn't find a path" << std::endl;
    return -1;
}

int main(int argc, char** argv) {
    std::string filename(argv[1]);
    const auto parsed_file = io_utils::parseInputFile(std::filesystem::path(filename));

    unordered_map<State, vector<State>, StateHash> came_from{};

    int value = part1(parsed_file);

    std::cout << value << std::endl;

    return 0;
}