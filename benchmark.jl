using BenchmarkTools, AoC2024

include(joinpath(@__DIR__, "test/setup_tests.jl"))

suite = BenchmarkGroup()

for lname in string.(instances(Languages))
    suite[lname] = BenchmarkGroup([lname])
end

for lname in instances(Languages), day_num_str in day_num_strs[1:4]
    p = first(get_all_inputs(day_num_str))
    input_path = joinpath(pkg_dir, "input", p)
    suite[string(lname)][day_num_str] = @benchmarkable run_solution($input_path, $day_num_str, Val($lname))
end

results = run(suite, verbose = false, samples = 1000, evals=3, seconds = 1)

for lname in string.(instances(Languages))
    display(results[lname])
end
