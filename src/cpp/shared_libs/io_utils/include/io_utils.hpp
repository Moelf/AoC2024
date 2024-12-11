#pragma once

#include <filesystem>
#include <vector>

namespace io_utils {

namespace fs = std::filesystem;

// Parse input text files into vector of strings separated by line
std::vector<std::string> parseInputFile(const fs::path& path);

template <typename T = std::string>
T stringToNumber(const std::string & arg);

template<typename T = std::string>
std::vector<T> splitString(const std::string & line, const std::string && delim);

std::vector<int> splitStringIntoNumbers(const std::string& line, char delim);

} // io_utils

#include "io_utils.inl"
