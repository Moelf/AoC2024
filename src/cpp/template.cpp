#include "io_utils.hpp"
#include <vector>

using namespace std;

int main(int argc, char** argv) {
    std::string filename(argv[1]);
    const auto parsed_file = io_utils::parseInputFile(std::filesystem::path(filename));

    return 0;
}