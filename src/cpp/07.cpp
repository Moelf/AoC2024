#include "io_utils.hpp"
#include <vector>
#include <cmath>

using namespace std;


int getNumDigits(long num){
    int v = 0;

    while (num != 0) {
        num /= 10;
        v++;
    }
    return v;
}

bool part_1(const long & target, const vector<int>& operands, const long& current_sum, int curr_index, bool p2 = false) {
    if (current_sum > target) {
        return false;
    }

    if (curr_index == operands.size()) {
        return current_sum == target;
    }

    vector<long> possible_values; possible_values.reserve(3);
    possible_values = {
        current_sum + operands[curr_index],
        current_sum * operands[curr_index]
    };

    if (p2) {
        int numDigits = getNumDigits(operands[curr_index]);
        possible_values.push_back(
            current_sum * static_cast<long>(std::pow(10, numDigits)) + operands[curr_index]
        );
    }

    for (const auto & v : possible_values) {
        bool branch_val = part_1(target, operands, v, curr_index + 1, p2);
        if (branch_val) {
            return true;
        }
    }

    return false;
}

int main(int argc, char** argv) {
    std::string filename(argv[1]);
    const auto parsed_file = io_utils::parseInputFile(std::filesystem::path(filename));

    long p1_viable{0};
    vector<vector<int>> inputs(parsed_file.size());
    for (int idx = 0; idx < parsed_file.size(); idx++) {
        const auto & l = parsed_file[idx];
        auto parsed = io_utils::splitString(l, string(": "));
        long target = std::stol(parsed.front());
        inputs[idx] = io_utils::splitStringIntoNumbers(parsed.back(), ' ');
        long first_num {inputs[idx].front()};

        bool result = part_1(target, inputs[idx], first_num, 1);

        if (result) {
            p1_viable += target;
        }
    }

    std::cout << p1_viable << std::endl;

    long p2_viable{0};
    for (int idx = 0; idx < parsed_file.size(); idx++) {
        const auto & l = parsed_file[idx];
        auto parsed = io_utils::splitString(l, string(": "));
        long target = std::stol(parsed.front());
        long first_num {inputs[idx].front()};

        bool result = part_1(target, inputs[idx], first_num, 1, true);

        if (result) {
            p2_viable += target;
        }
    }

    std::cout << p2_viable << std::endl;

    return 0;
}