#include "io_utils.hpp"
#include <vector>
#include <unordered_set>

using namespace std;

vector<vector<int>> parseDay2(const vector<string>& lines) {
    vector<vector<int>> parsed;
    for (const auto & l : lines) {
        parsed.push_back(io_utils::splitString<int>(l, string(" ")));
    }
    return parsed;
}

bool isRowValid(const vector<int>& row) {
    bool increasing;
    for (int idx = 1; idx < row.size(); idx++) {
        if (idx == 1) {
            increasing = row[idx] > row[idx - 1];
        } else {
            if (row[idx] > row[idx - 1] != increasing) {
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
    for (int row_idx = 0; row_idx < matrix.size(); row_idx++) {
        if (isRowValid(matrix[row_idx])) {
            safe_count++;
        } else {
            invalid_row_idx.push_back(row_idx);
        }
    }

    std::cout << "P1: " << safe_count << std::endl;

    unordered_set<int> salvageable{};
    for (const auto r_idx : invalid_row_idx) {
        for (int item_idx = 0; item_idx < matrix[r_idx].size(); item_idx++) {
            auto & row = matrix[r_idx];
            vector<int> row_first_half(row.begin(), row.begin() + item_idx);
            std::copy(row.begin() + item_idx + 1, row.end(), std::back_inserter(row_first_half));
            bool validity = isRowValid(row_first_half);
            if (validity) {
                salvageable.insert(r_idx);
            }
        }
    }
    std::cout << "P2: " << safe_count + salvageable.size() << std::endl;

    return 0;
}