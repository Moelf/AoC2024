#include "io_utils.hpp"
#include <eigen3/Eigen/Dense>

#include <vector>

using namespace std;

int x_lim = 101;
int y_lim = 103;

void printMap(const Eigen::Map<Eigen::VectorXi>& px, const Eigen::Map<Eigen::VectorXi>& py) {
    vector<vector<char>> map(y_lim, vector<char>(x_lim, '.'));

    for (int idx = 0; idx < px.size(); idx++) {
        map[py(idx)][px(idx)] = 'x';
    }

    for (const auto & l : map) {
        for (const auto & r : l) {
            std::cout << r;
        }
        std::cout << std::endl;
    }
}

float sparse_entropy(const Eigen::Map<Eigen::VectorXi>& px, const Eigen::Map<Eigen::VectorXi>& py) {
    int num_partitions{4};

    float x_border = 101.f / num_partitions;
    float y_border = 103.f / num_partitions;

    float total_count = x_border * y_border;

    float total_entropy = 0;

    for (int x_idx = 0; x_idx < num_partitions; x_idx++) {
        for (int y_idx = 0; y_idx < num_partitions; y_idx++) {
            auto x = (px.array() > x_border * x_idx) && (px.array() < x_border * (x_idx + 1));
            auto y = (py.array() > y_border * y_idx) && (py.array() < y_border * (y_idx + 1));

            int count = (x && y).count();
            if (count == 0) {
                continue;
            }

            float prob_1 = count / total_count;
            total_entropy -= (prob_1 * log2(prob_1) + (1 - prob_1) * log(1 - prob_1));
        }
    }

    return total_entropy;
}

int main(int argc, char** argv) {
    std::string filename(argv[1]);
    const auto parsed_file = io_utils::parseInputFile(std::filesystem::path(filename));

    vector<int> vrx;
    vector<int> vry;
    vector<int> vvx;
    vector<int> vvy;
    for (const auto & r : parsed_file) {
        int px, py, vxr, vyr;
        sscanf(r.c_str(), "p=%d,%d v=%d,%d", &px, &py, &vxr, &vyr);
        vrx.push_back(px);
        vry.push_back(py);
        vvx.push_back(vxr);
        vvy.push_back(vyr);
    }

    Eigen::Map<Eigen::VectorXi> px(vrx.data(), vrx.size());
    Eigen::Map<Eigen::VectorXi> py(vry.data(), vry.size());
    Eigen::Map<Eigen::VectorXi> vx(vvx.data(), vvx.size());
    Eigen::Map<Eigen::VectorXi> vy(vvy.data(), vvy.size());

    int x_lim = 101;
    int y_lim = 103;

    for (int idx = 0; idx < 100; idx++) {
        px += vx;
        py += vy;

        px = (px.array() < 0).select(x_lim + px.array(), px);
        px = (px.array() >= x_lim).select(px.array() - x_lim, px);

        py = (py.array() < 0).select(y_lim + py.array(), py);
        py = (py.array() >= y_lim).select(py.array() - y_lim, py);
    }

    int q1 = ((px.array() < x_lim / 2) && (py.array() < y_lim / 2)).count();
    int q2 = ((px.array() > x_lim / 2) && (py.array() < y_lim / 2)).count();
    int q3 = ((px.array() < x_lim / 2) && (py.array() > y_lim / 2)).count();
    int q4 = ((px.array() > x_lim / 2) && (py.array() > y_lim / 2)).count();

    Eigen::Vector4i v;
    v << q1, q2, q3, q4;
    std::cout << v.prod() << std::endl;

    float min_entropy = 1000;
    int min_idx = 0;
    for (int idx = 0; idx < 101 * 103; idx++) {

        px += vx;
        py += vy;

        px = (px.array() < 0).select(x_lim + px.array(), px);
        px = (px.array() >= x_lim).select(px.array() - x_lim, px);

        py = (py.array() < 0).select(y_lim + py.array(), py);
        py = (py.array() >= y_lim).select(py.array() - y_lim, py);

        float entr = sparse_entropy(px, py);
        if (entr < min_entropy) {
            min_idx = idx;
            min_entropy = entr;
        }
    }
    // 100 from part 1, +1 from idx
    std::cout << min_idx + 100 + 1 << std::endl;

    return 0;
}