#include "io_utils.hpp"

#include <string>
#include <vector>
#include <unordered_map>
#include <algorithm>

using namespace std;

void parseDay1Input(const std::vector<std::string>& lines, vector<int>& left, vector<int>& right) {
    for (const auto & l : lines) {
        const auto nums = io_utils::splitString<int>(l, std::string("   "));
        left.push_back(nums.front());
        right.push_back(nums.back());
    }
    return;
}

int main(int argc, char** argv) {
    
    std::string filename(argv[1]);
    const auto parsed_file = io_utils::parseInputFile(std::filesystem::path(filename));

    vector<int> left, right;
    parseDay1Input(parsed_file, left, right);
    
    sort(left.begin(), left.end());
    sort(right.begin(), right.end());
    int sum = 0;
    for (size_t idx = 0; idx < left.size(); idx++) {
        sum += abs(left[idx] - right[idx]);
    }

    std::cout << "p1: " << sum << std::endl;

    unordered_map<int, int> counts;
    for (const auto& v : right) {
        counts[v] += 1;
    }

    size_t p2 = 0;
    for_each(left.begin(), left.end(), [&p2, &counts](const auto& k) {
        p2 += counts[k] * k;
    });

    std::cout << "p2: " << p2 << std::endl;

    return 0;
}