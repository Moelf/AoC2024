#include "io_utils.hpp"
#include <vector>
#include <list>

using namespace std;

struct Interval {
    int id = 0;
    int size = 0;
    bool empty {false};
    bool skipped {false};
};

/**

    bool sample = false;

    if (sample) {
        for (const auto & iter : disk_space) {
            for (int idx = 0; idx < iter.size; idx++) {
                if (iter.empty) {
                    std::cout << ".";
                } else {
                    std::cout << iter.id;
                }
            }
            std::cout << "|";
        }
        std::cout << std::endl;
    }
 */

void printList(const list<Interval>& list) {
    for (const auto & iter : list) {
        for (int idx = 0; idx < iter.size; idx++) {
            if (iter.empty) {
                std::cout << ".";
            } else {
                std::cout << iter.id;
            }
        }
        std::cout << "|";
    }
    std::cout << std::endl;
}

size_t score(const list<Interval>& list) {
    size_t score{0};
    int idx{0};
    for (const auto & iter : list) {
        for (int count = 0; count < iter.size; count++) {
            if (!iter.empty) {
                score += idx * iter.id;
            }
            idx++;
        }
    }
    return score;
}

int main(int argc, char** argv) {
    std::string filename(argv[1]);
    const auto parsed_file = io_utils::parseInputFile(std::filesystem::path(filename));

    // Setup:
    vector<int> inputs {};
    for (const char& n : parsed_file.front()) {
        inputs.push_back(static_cast<int>(n - '0'));
    }

    list<Interval> disk_space{};
    for (int idx = 0; idx < inputs.size(); idx++) {
        Interval curr {
            idx / 2,
            inputs[idx],
            idx % 2 == 1
        };

        if (curr.size == 0) {
            continue;
        }

        disk_space.push_back(curr);
    }

    auto p2_space = disk_space;

    // p1
    // Guaranteed to find one
    auto available_space_iter = std::find_if(disk_space.begin(), disk_space.end(), [](const Interval inter){
        return inter.empty;
    });

    auto r_iter = std::find_if(disk_space.rbegin(), disk_space.rend(), [](const Interval inter){
        return !inter.empty;
    });

    while (r_iter != disk_space.rend()) {
        if (available_space_iter->size > r_iter->size) {
            available_space_iter->size -= r_iter->size;
            disk_space.insert(available_space_iter, Interval{r_iter->id, r_iter->size, false});

            r_iter->empty = true;
            r_iter = std::find_if(r_iter, disk_space.rend(), [](const Interval inter){
                return !inter.empty;
            });

        } else if (available_space_iter->size < r_iter->size) {
            available_space_iter->id = r_iter->id;
            available_space_iter->empty = false;
            r_iter->size -= available_space_iter->size;

            available_space_iter = std::find_if(available_space_iter, disk_space.end(), [](const Interval inter){
                return inter.empty;
            });
        } else { // what if they equals
            available_space_iter->id = r_iter->id;
            available_space_iter->empty = false;
            r_iter->empty = true;
            r_iter = std::find_if(r_iter, disk_space.rend(), [](const Interval inter){
                return !inter.empty;
            });

            available_space_iter = std::find_if(available_space_iter, disk_space.end(), [](const Interval inter){
                return inter.empty;
            });
        }

        int forward = std::distance(disk_space.begin(), available_space_iter);
        int put_back = std::distance(disk_space.begin(), r_iter.base());

        if (forward >= put_back) {
            break;
        }
    }

    size_t p1 = score(disk_space);
    std::cout << p1 << std::endl;

    // p2
    // Guaranteed to find one
    available_space_iter = std::find_if(p2_space.begin(), p2_space.end(), [](const Interval inter){
        return inter.empty;
    });

    r_iter = std::find_if(p2_space.rbegin(), p2_space.rend(), [](const Interval inter){
        return !inter.empty;
    });

    while (r_iter != p2_space.rend()) {
        auto first_fit_space = std::find_if(p2_space.begin(), p2_space.end(), [&r_iter](const Interval inter){
            return inter.empty && inter.size >= r_iter->size;
        });

        int forward = std::distance(p2_space.begin(), first_fit_space);
        int put_back = std::distance(p2_space.begin(), r_iter.base());

        if (first_fit_space != p2_space.end() && forward < put_back) {

            if (first_fit_space->size > r_iter->size) {
                p2_space.insert(first_fit_space, Interval{r_iter->id, r_iter->size, false, true});
                first_fit_space->size -= r_iter->size;
            } else {
                first_fit_space->id = r_iter->id;
                first_fit_space->empty = false;
                first_fit_space->skipped = true;
            }
            r_iter->empty = true;
            r_iter->skipped = true;
        } else {
            r_iter->skipped = true;
        }

        r_iter = std::find_if(r_iter, p2_space.rend(), [](const Interval& inter){
            return !inter.empty && !inter.skipped;
        });
    }

    size_t p2 = score(p2_space);
    std::cout << p2 << std::endl;

    return 0;
}
