#include "io_utils.hpp"
#include <vector>

using namespace std;

vector<vector<int>> search_directions {
    {1, 0},
    {1, 1},
    {1, -1},
    // {0, 0},
    {0, 1},
    {0, -1},
    {-1, 0},
    {-1, 1},
    {-1, -1},
};

vector<char> matching {
    'M', 'A', 'S'
};

// Anchor is M
vector<vector<int>> lr_search {
    {2, 0},
    {1, 1},
    {2, 2},
    {0, 2}
};

vector<char> lr_value {'M', 'A', 'S', 'S'};

vector<char> ud_value {'S', 'A', 'S', 'M'};

vector<vector<char>> matched_value {lr_value, lr_value, ud_value, ud_value};

vector<vector<int>> modifiers {
    {1, 1},
    {1, -1},
    {1, 1},
    {-1, 1}
};


int main(int argc, char** argv) {
    std::string filename(argv[1]);
    const auto parsed_file = io_utils::parseInputFile(std::filesystem::path(filename));

    // p1
    int count{0};
    for (int row_idx = 0; row_idx < parsed_file.size(); row_idx++) {
        for (int col_idx = 0; col_idx < parsed_file.front().size(); col_idx++) {
            if (parsed_file[row_idx][col_idx] != 'X') {
                continue;
            }

            for (auto dir : search_directions) {
                int curr_r = row_idx;
                int curr_c = col_idx;

                bool success{true};
                for (int step = 0; step < 3; step++) {
                    curr_r += dir.front();
                    curr_c += dir.back();

                    if (curr_r < 0 || curr_r >= parsed_file.size() || curr_c < 0 || curr_c >= parsed_file.front().size()) {
                        success = false;
                        break;
                    }

                    if (parsed_file[curr_r][curr_c] != matching[step]) {
                        success = false;
                        break;
                    }
                }

                if (success) {
                    count += 1;
                }
            }
        }
    }
    std::cout << count << std::endl;

    // p2
    int p2_count{0};
    for (int row_idx = 0; row_idx < parsed_file.size(); row_idx++) {
        for (int col_idx = 0; col_idx < parsed_file.front().size(); col_idx++) {
            if (parsed_file[row_idx][col_idx] != 'M') {
                continue;
            }

            for (int mod_idx = 0; mod_idx < modifiers.size(); mod_idx++) {
                bool success{true};
                auto modifier = modifiers[mod_idx];

                for (int step_idx = 0; step_idx < lr_search.size(); step_idx++) {

                    int curr_r = row_idx + lr_search[step_idx].front() * modifier.front();
                    int curr_c = col_idx + lr_search[step_idx].back() * modifier.back();

                    if (curr_r < 0 || curr_r >= parsed_file.size() || curr_c < 0 || curr_c >= parsed_file.front().size()) {
                        success = false;
                        break;
                    }

                    if (parsed_file[curr_r][curr_c] != matched_value[mod_idx][step_idx]) {
                        success = false;
                        break;
                    }
                }
                if (success) {
                    p2_count++;
                }
            }
        }
    }

    std::cout << p2_count << std::endl;

    return 0;
}