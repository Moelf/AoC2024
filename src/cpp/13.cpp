#include "io_utils.hpp"

#include "eigen3/Eigen/Dense"

#include <numeric>
#include <vector>

using namespace std;

void inputLine(const string& line, double& r1, double& r2) {
    auto start = line.find_first_of('+');
    r1 = std::stof(line.substr(start + 1, 2));

    auto y_start = line.find_first_of('+', start + 1);
    r2 = std::stof(line.substr(y_start + 1, 2));
}

void targetLine(const string& line, double& rx, double& ry) {
    auto x_start = line.find_first_of('=');
    auto x_end = line.find_first_of(',');
    rx = std::stof(line.substr(x_start + 1, x_end - x_start));

    auto y_start = line.find_first_of('=', x_end);
    ry = std::stof(line.substr(y_start + 1));
}

size_t part1(const vector<string>& parsed, bool offset = false) {
    size_t token{0};
    for (int idx = 0; idx < parsed.size(); idx += 4) {
        double r11, r12, r21, r22;
        double b1, b2;
        inputLine(parsed[idx], r11, r21);
        inputLine(parsed[idx + 1], r12, r22);
        targetLine(parsed[idx + 2], b1, b2);

        if (offset) {
            b1 += 10000000000000;
            b2 += 10000000000000;
        }

        auto det = r11 * r22 - r12 * r21;
        double x1 = (b1 * r22 - b2 * r12) / det;
        double x2 = (r11 * b2 - r21 * b1) / det;

        if (abs(x1 - round(x1)) < 1e-6 && abs(x2 - round(x2)) < 1e-6) {
            token += 3 * round(x1) + round(x2);
        }
    }

    return token;
}

int main(int argc, char** argv) {
    std::string filename(argv[1]);
    const auto parsed_file = io_utils::parseInputFile(std::filesystem::path(filename));

    size_t p1 = part1(parsed_file);
    std::cout << p1 << std::endl;

    size_t p2 = part1(parsed_file, true);
    std::cout << p2 << std::endl;

    return 0;
}
