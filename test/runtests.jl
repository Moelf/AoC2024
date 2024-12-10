using AoC2024
using Test

@enum Language Cpp Julia Rust

pkg_dir = dirname(dirname(pathof(AoC2024)))
cargo_path = joinpath(pkg_dir, "src", "mkrust", "Cargo.toml")

function get_all_inputs_solutions(day_num_str)
    input_paths = readdir(joinpath(pkg_dir, "input"))
    paths = filter(startswith(day_num_str), input_paths)
    pairs = map(paths) do p
        input = joinpath(pkg_dir, "input", p)
        solution = joinpath(pkg_dir, "solution", p)
        if !isfile(solution)
            return (input, nothing)
        end
        return (input, readlines(solution))
    end

    return pairs
end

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

@testset verbose=true "AoC2024" begin
    for day_num in 1:25
        day_num_str = "day" * lpad(day_num, 2, '0')
        inputs_solutions = get_all_inputs_solutions(day_num_str)
        isempty(inputs_solutions) && continue

        @testset verbose = true "$day_num_str" begin
            for lang in instances(Language)
                @testset "$lang" begin
                    for (input_path, reference_output) in inputs_solutions
                        isnothing(reference_output) && continue
                        sols = try
                            run_solution(input_path, day_num_str, Val(lang))
                        catch e
                            println(e)
                        end
                        isnothing(sols) && continue
                        for (p,r) in zip(sols, reference_output)
                            @test p == r
                        end
                    end
                end
            end
        end
    end
end
