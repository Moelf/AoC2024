#include "io_utils.hpp"

#include <string>
#include <vector>
#include <unordered_map>
#include <algorithm>

using namespace std;

void parseDay1Input(const std::vector<std::string>& lines, vector<int>& left, vector<int>& right) {
    left.reserve(lines.size());
    right.reserve(lines.size());
    for (const auto & l : lines) {
        size_t first_space = l.find(' ');
        left.push_back(stoi(l.substr(0, first_space)));
        size_t last_space = l.find_first_not_of(' ', first_space);
        right.push_back(stoi(l.substr(last_space)));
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

    std::cout << sum << std::endl;

    unordered_map<int, int> counts;
    for (const auto& v : right) {
        counts[v] += 1;
    }

    size_t p2 = 0;
    for_each(left.begin(), left.end(), [&p2, &counts](const auto& k) {
        p2 += counts[k] * k;
    });

    std::cout << p2 << std::endl;

    return 0;
}