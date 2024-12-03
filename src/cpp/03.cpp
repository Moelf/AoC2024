#include "io_utils.hpp"
#include <regex>
#include <string>


int main(int argc, char** argv) {
    std::string filename(argv[1]);
    const auto parsed_file = io_utils::parseInputFile(std::filesystem::path(filename));

    std::regex pattern("mul\\((\\d{1,3}),(\\d{1,3})\\)");

    size_t value = 0;
    for (const auto & row : parsed_file) {
        std::sregex_iterator it(row.begin(), row.end(), pattern);

        std::sregex_iterator end;
        for (auto i = it; i != end; ++i) {
            std::smatch match = *i;
            int first_num = std::stoi(match[1]);
            int second_num = std::stoi(match[2]);

            value += first_num * second_num;
        }

    }
    std::cout << value << std::endl;

    size_t p2 = 0;
    std::regex p2_pattern("mul\\((\\d{1,3}),(\\d{1,3})\\)|do\\(\\)|don't\\(\\)");
    bool enabled{true};
    for (const auto & row : parsed_file) {
        std::sregex_iterator it(row.begin(), row.end(), p2_pattern);
        std::sregex_iterator end;

        for (auto i = it; i != end; ++i) {
            std::smatch match = *i;

            if (match[0] == "do()") {
                enabled = true;
            } else if (match[0] == "don't()") {
                enabled = false;
            } else {
                if (enabled) {
                    int first_num = std::stoi(match[1]);
                    int second_num = std::stoi(match[2]);

                    p2 += first_num * second_num;
                }
            }
        }

    }
    std::cout << p2 << std::endl;

    return 0;
}