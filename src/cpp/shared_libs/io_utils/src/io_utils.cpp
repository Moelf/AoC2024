#include "io_utils.hpp"

namespace io_utils {

std::vector<std::string> parseInputFile(const fs::path& path) {
    if (!fs::exists(path)) {
        std::cerr << "File doesn't exist: " << path << std::endl;
        return {};
    }

    std::ifstream file(path);

    std::vector<std::string> parsed_file;
    std::string line;
    while (std::getline(file, line)) {  
        parsed_file.push_back(line);  
    }

    return parsed_file;
}

std::vector<int> splitStringIntoNumbers(const std::string& line, char delim) {
    std::vector<int> result{};
    size_t first_non_space = line.find_first_not_of(delim);
    size_t first_space = line.find_first_of(delim, first_non_space);

    while (first_non_space != std::string::npos) {
        result.push_back(std::stoi(line.substr(first_non_space, first_space)));
        first_non_space = line.find_first_not_of(delim, first_space);
        first_space = line.find_first_of(delim, first_non_space);
    }
    return result;
}

} // io_utils
