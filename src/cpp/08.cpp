#include "io_utils.hpp"
#include <vector>
#include <unordered_map>

using namespace std;


bool isInBound(const vector<string> & map, const vector<int>& coord) {
    return coord.front() >= 0 && coord.front() < map.size() && coord.back() >= 0 && coord.back() < map.front().size();
}

vector<vector<int>> genAntinode(
    const vector<int>& p1,
    const vector<int>& p2,
    const vector<string>& map,
    bool part2
) {

    if (!part2) {
        int q1x = p2.front() - (p1.front() - p2.front());
        int q1y = p2.back() - (p1.back() - p2.back());
        int q2x = p1.front() - (p2.front() - p1.front());
        int q2y = p1.back() - (p2.back() - p1.back());
        return {{q1x, q1y}, {q2x, q2y}};
    }

    vector<vector<int>> result{};

    int p1p2x = p2.front() - p1.front();
    int p1p2y = p2.back() - p1.back();
    int qx = p2.front();
    int qy = p2.back();
    while (isInBound(map, {qx, qy})) {
        result.push_back({qx, qy});
        qx += p1p2x;
        qy += p1p2y;
    }

    int gx = p1.front();
    int gy = p1.back();
    while (isInBound(map, {gx, gy})) {
        result.push_back({gx, gy});
        gx -= p1p2x;
        gy -= p1p2y;
    }
    
    return result;
}

int main(int argc, char** argv) {
    std::string filename(argv[1]);
    const auto parsed_file = io_utils::parseInputFile(std::filesystem::path(filename));

    vector<vector<char>> map(parsed_file.size(), vector<char>(parsed_file.front().size()));
    vector<vector<char>> p2_map = map;

    unordered_map<char, vector<vector<int>>> antennas{};
    for (int r_idx = 0; r_idx < parsed_file.size(); r_idx++) {
        for (int c_idx = 0; c_idx < parsed_file.front().size(); c_idx++) {
            const char loc = parsed_file[r_idx][c_idx];
            if (loc != '.') {
                antennas[loc].push_back({r_idx, c_idx});
            }
        }
    }

    for (const auto & [_, antenna_loc] : antennas) {
    // For each distinct antennas
        for (int idx = 0; idx < antenna_loc.size(); idx++) {
            for (int sec_idx = idx + 1; sec_idx < antenna_loc.size(); sec_idx++) {
            // For each antenna pairs
                auto new_pos = genAntinode(antenna_loc.at(idx), antenna_loc.at(sec_idx), parsed_file, false);
                for (const auto & each_new_pos : new_pos) {
                    if (isInBound(parsed_file, each_new_pos)) {
                        map[each_new_pos.front()][each_new_pos.back()] = '#';
                    }
                }
            }
        }
    }

    int p1{0};
    for (const auto & r : map) {
        for (const auto & l : r) {
            if (l == '#') {
                p1++;
            }
        }
    }

    std::cout << p1 << std::endl;

    for (const auto & [_, antenna_loc] : antennas) {
        for (int idx = 0; idx < antenna_loc.size(); idx++) {
            for (int sec_idx = idx + 1; sec_idx < antenna_loc.size(); sec_idx++) {
                auto new_pos = genAntinode(
                    antenna_loc.at(idx),
                    antenna_loc.at(sec_idx),
                    parsed_file,
                    true
                );

                for (const auto & each_new_pos : new_pos) {
                    if (isInBound(parsed_file, each_new_pos)) {
                        p2_map[each_new_pos.front()][each_new_pos.back()] = '#';
                    }
                }
            }
        }
    }

    int p2{0};
    for (const auto & r : p2_map) {
        for (const auto & l : r) {
            if (l == '#') {
                p2++;
            }
        }
    }

    std::cout << p2 << std::endl;

    return 0;
}
