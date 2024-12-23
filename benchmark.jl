using BenchmarkTools, AoC2024

include(joinpath(@__DIR__, "test/setup_tests.jl"))

suite = BenchmarkGroup()

day_range = 1:mk_rust_progress
for day_num_str in day_num_strs[day_range]
    suite[day_num_str] = BenchmarkGroup([day_num_str])
end

for lname in instances(Languages), day_num_str in day_num_strs[day_range]
    p = first(get_all_inputs(day_num_str))
    input_path = joinpath(pkg_dir, "input", p)
    if !can_run_solution(day_num_str, lname)
        continue
    end
    suite[day_num_str][string(lname)] = @benchmarkable run_solution($input_path, $day_num_str, Val($lname))
end

results = run(suite, verbose = false, samples = 1000, evals=1, seconds = 3)

for day_num_str in day_num_strs[day_range]
    display(results[day_num_str])
end
