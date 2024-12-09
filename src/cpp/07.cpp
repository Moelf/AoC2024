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

bool part_1(const long & target, const vector<long>& operands, const long& current_sum, int curr_index, bool p2 = false) {

    if (current_sum > target) {
        return false;
    }

    if (curr_index == operands.size()) {
        return current_sum == target;
    }


    vector<long> possible_values{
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
    for (const auto & l : parsed_file) {
        auto parsed = io_utils::splitString(l, string(": "));
        long target = std::stol(parsed.front());
        vector<long> operands = io_utils::splitString<long>(parsed.back(), string(" "));
        long first_num {operands.front()};

        bool result = part_1(target, operands, first_num, 1);

        if (result) {
            p1_viable += target;
        }
    }

    std::cout << p1_viable << std::endl;

    long p2_viable{0};
    for (const auto & l : parsed_file) {
        auto parsed = io_utils::splitString(l, string(": "));
        long target = std::stol(parsed.front());
        vector<long> operands = io_utils::splitString<long>(parsed.back(), string(" "));
        long first_num {operands.front()};

        bool result = part_1(target, operands, first_num, 1, true);

        if (result) {
            p2_viable += target;
        }
    }

    std::cout << p2_viable << std::endl;

    return 0;
}