@enum Languages Cpp Julia Rust

const pkg_dir = dirname(@__DIR__)
const cargo_path = joinpath(pkg_dir, "src", "mkrust", "Cargo.toml")

const day_num_strs = "day" .* lpad.(1:25, 2, '0')

const mk_rust_progress = (
    joinpath(pkg_dir, "src", "mkrust", "src")
    |> readdir
    |> filter(startswith("day"))
    .|> (s -> s[4:5])
    .|> (s -> parse(Int, s))
    |> maximum
)

function get_all_inputs(day_num_str)
    input_paths = readdir(joinpath(pkg_dir, "input"))
    return filter(startswith(day_num_str), input_paths)
end

can_run_solution(day_num_str, ::Val{Cpp}) = joinpath(pkg_dir, "bazel-bin/src/cpp/$day_num_str") |> isfile
can_run_solution(day_num_str, ::Val{Rust}) = mk_rust_progress >= parse(Int, day_num_str[4:5])
can_run_solution(day_num_str, ::Val{Julia}) = true

function run_solution(input_path, day_num_str, ::Val{Cpp})
    exec_path = joinpath(pkg_dir, "bazel-bin/src/cpp/$day_num_str")
    return readlines(`$exec_path $input_path`)
end

function run_solution(input_path, day_num_str, ::Val{Rust})
    exec_path = joinpath(pkg_dir, "src/mkrust/target/release/mkrust")
    return readlines(`$exec_path $day_num_str $input_path`)
end

function run_solution(input_path, day_num_str, ::Val{Julia})
    func = getproperty(AoC2024, Symbol(day_num_str))
    string.(func(input_path))
end

run(`bazel build --noshow_progress --noshow_loading_progress //...`)
run(`cargo build --manifest-path $cargo_path --release`)
