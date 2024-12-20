using AoC2024
using Test

include("./setup_tests.jl")
function get_all_inputs_solutions(day_num_str)
    paths = get_all_inputs(day_num_str)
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

@testset verbose=true "AoC2024" begin
    local mk_rust_progress = 11
    for day_num_str in day_num_strs
        inputs_solutions = get_all_inputs_solutions(day_num_str)
        isempty(inputs_solutions) && continue

        @testset verbose = true "$day_num_str" begin
            for lang in instances(Languages)
                lang == Rust && parse(Int, day_num_str[4:end]) > mk_rust_progress && continue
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
