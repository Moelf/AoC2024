#include "io_utils.hpp"
#include <string>
#include <vector>
#include <unordered_map>
#include <unordered_set>

using namespace std;

int main(int argc, char** argv) {
    std::string filename(argv[1]);
    const auto parsed_file = io_utils::parseInputFile(std::filesystem::path(filename));

    vector<string> rules {};
    vector<string> updates{};

    bool rules_lines{true};
    for (const auto & r : parsed_file) {
        if (r == "") {
            rules_lines = false;
            continue;
        }

        if (rules_lines) {
            if (r != "") {
                rules.push_back(r);
            }
        } else {
            updates.push_back(r);
        }
    }


    unordered_map<int, unordered_set<int>> page_to_requirements{};
    for (const auto & l : rules) {
        auto values = io_utils::splitStringIntoNumbers(l, '|');
        page_to_requirements[values.back()].insert(values.front());
    }

    int value{0};
    vector<int> incorrect_row{};
    for (int idx = 0; idx < updates.size(); idx++) {
        const auto & update = updates.at(idx);
        auto pages = io_utils::splitStringIntoNumbers(update, ',');
        bool violated = false;
        
        for (int curr = 0; curr < pages.size(); curr++) {
            auto possible_violations = page_to_requirements[pages[curr]];
            for (int subseq = curr + 1; subseq < pages.size(); subseq++) {
                // An update that needs to be in the front is found after the page
                violated |= possible_violations.find(pages[subseq]) != possible_violations.end();

                if (violated) {
                    break;
                }
            }

            if (violated) {
                break;
            }
        }
        if (!violated) {
            value += pages[pages.size() / 2];
        } else {
            incorrect_row.push_back(idx);
        }
    }
    std::cout << value << std::endl;

    int p2_value{0};
    for (auto idx : incorrect_row) {
        const auto& update = updates.at(idx);
        auto pages = io_utils::splitStringIntoNumbers(update, ',');
        sort(pages.begin(), pages.end(), [&page_to_requirements](const auto v1, const auto v2) {
            const auto & set = page_to_requirements[v1];
            // v1 is indeed v2, then v2 need to be not in v1's requirements
            // So it can't be found
            return set.find(v2) == set.end();
        });

        p2_value += pages[pages.size() / 2];
    }

    std::cout << p2_value << std::endl;
    

    return 0;
}