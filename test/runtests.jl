using AoC2024
using Test

pkg_dir = dirname(dirname(pathof(AoC2024)))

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

function run_solution(input_path, day_num_str)
    original_stdout = stdout
    rd, wr = redirect_stdout()
    func = getproperty(AoC2024, Symbol(day_num_str))
    func(input_path)
    close(wr)
    redirect_stdout(original_stdout)
    result = readlines(rd)
    return result
end

@testset "Advent of Code 2024" begin
    cookie = ""
    for day_num in 1:25
        day_num_str = "day" * lpad(day_num, 2, '0')
        input_path = joinpath(pkg_dir, "input", "$(day_num_str)_jerry.txt")
        inputs_solutions = get_all_inputs_solutions(day_num_str)
        isempty(inputs_solutions) && continue

        @testset verbose = true "Day $day_num_str" begin
            for (input_path, reference_output) in inputs_solutions
                isnothing(reference_output) && continue
                @test run_solution(input_path, day_num_str) == reference_output
            end
        end
    end
end
