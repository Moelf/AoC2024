#include "io_utils.hpp"
#include <vector>

using namespace std;

vector<vector<int>> dir = {
    {-1, 0},
    {0, 1},
    {1, 0},
    {0, -1}
};

int main(int argc, char** argv) {
    std::string filename(argv[1]);
    auto parsed_file = io_utils::parseInputFile(std::filesystem::path(filename));

    vector<vector<char>> map{};
    for (const auto & l : parsed_file) {
        vector<char> row{};
        for (const auto & c : l) {
            row.push_back(c);
        }
        map.push_back(row);
    }

    int gsr{0}, gsc{0};
    for (int r_idx = 0; r_idx < parsed_file.size(); r_idx++) {
        for (int c_idx = 0; c_idx < parsed_file.front().size(); c_idx++) {
            if (parsed_file[r_idx][c_idx] == '^') {
                gsr = r_idx;
                gsc = c_idx;
                break;
            }
        }
    }

    int max_r = parsed_file.size();
    int max_c = parsed_file.front().size();
    auto out_of_bound = [&max_r, &max_c](int r, int c) {
        bool r_oob = r >= 0 && r < max_r;
        bool c_oob = c >= 0 && c < max_c;
        return r_oob && c_oob;
    };

    int curr_dir = 0;
    int gr = gsr; int gc = gsc;
    while (true) {
        int temp_gr = gr + dir[curr_dir].front();
        int temp_gc = gc + dir[curr_dir].back();

        if (!out_of_bound(temp_gr, temp_gc)) {
            break;
        } else if (map[temp_gr][temp_gc] == '#') {
            curr_dir++;
            curr_dir %= dir.size();
        } else {
            gr = temp_gr;
            gc = temp_gc;
            map[temp_gr][temp_gc] = 'X';
        }
    }

    int count = 0;
    for (auto& r : map) {
        for (auto& c : r) {
            if (c == 'X') {
                count++;
                c = '.';
            }
        }
    }
    map[gsr][gsc] = '^';
    std::cout << count << std::endl;

    // p2
    vector<int> xr{};
    vector<int> xc{};
    for (int r_idx = 0; r_idx < map.size(); r_idx++) {
        for (int c_idx = 0; c_idx < map.front().size(); c_idx++) {
            if (map[r_idx][c_idx] == 'X') {
                xr.push_back(r_idx);
                xc.push_back(c_idx);
            }
        }
    }

    size_t map_size = map.front().size() * map.size();

    auto soln_map = map;

    for (int r = 0; r < map.size(); r++) {
        for (int c = 0; c < map.front().size(); c++) {
            if (map[r][c] == '^' || map[r][c] == '#') {
                continue;
            }

            vector<vector<char>> new_map = map;
            new_map[r][c] = '#';
            
            int sim_r = gsr;
            int sim_c = gsc;

            int count = 0;
            curr_dir = 0;
            while (true) {
                count++;
                int temp_gr = sim_r + dir[curr_dir].front();
                int temp_gc = sim_c + dir[curr_dir].back();

                if (!out_of_bound(temp_gr, temp_gc)) {
                    break;
                } else if (new_map[temp_gr][temp_gc] == '#') {
                    curr_dir++;
                    curr_dir %= dir.size();
                } else {
                    sim_r = temp_gr;
                    sim_c = temp_gc;
                }

                if (count > map_size * 2) {
                    break;
                }
            }

            if (count > map_size) {
                soln_map[r][c] = 'O';
            }
        }
    }

    int p2_count{0};
    for (const auto & l : soln_map) {
        for (const auto & c : l) {
            if (c == 'O') {
                p2_count ++;
            }
        }
    }
    std::cout << p2_count << std::endl;


    return 0;
}
