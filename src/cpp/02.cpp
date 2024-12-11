#include "io_utils.hpp"
#include <vector>
#include <cassert>
#include <unordered_set>

using namespace std;

vector<vector<int>> parseDay2(const vector<string>& lines) {
    vector<vector<int>> parsed;
    for (const auto & l : lines) {
        parsed.emplace_back(io_utils::splitStringIntoNumbers(l, ' '));
    }
    return parsed;
}

bool isRowValid(const vector<int>& row) {
    bool increasing;
    for (size_t idx = 1; idx < row.size(); idx++) {
        if (idx == 1) {
            increasing = row[idx] > row[idx - 1];
        } else {
            if ((row[idx] > row[idx - 1]) != increasing) {
                return false;
            }
        }

        int diff = abs(row[idx] - row[idx - 1]);
        if (diff > 3 || diff < 1) {
            return false;
        }
    }
    return true;
}

int main(int argc, char** argv) {
    std::string filename(argv[1]);
    const auto parsed_file = io_utils::parseInputFile(std::filesystem::path(filename));

    auto matrix = parseDay2(parsed_file);
    int safe_count = 0;
    vector<int> invalid_row_idx{};
    for (size_t row_idx = 0; row_idx < matrix.size(); row_idx++) {
        if (isRowValid(matrix[row_idx])) {
            safe_count++;
        } else {
            invalid_row_idx.push_back(row_idx);
        }
    }

    std::cout << safe_count << "\n";

    int salvageable{0};
    for (const auto r_idx : invalid_row_idx) {
        const auto & row = matrix[r_idx];
        for (size_t item_idx = 0; item_idx < matrix[r_idx].size(); item_idx++) {
            vector<int> row_first_half(row.begin(), row.begin() + item_idx);
            std::copy(row.begin() + item_idx + 1, row.end(), std::back_inserter(row_first_half));
            bool validity = isRowValid(row_first_half);
            if (validity) {
                salvageable++;
                break;
            }
        }
    }
    std::cout << safe_count + salvageable << std::endl;

    return 0;
}