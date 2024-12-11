using PrecompileTools: @setup_workload, @compile_workload

@setup_workload begin
    input_dir = dirname(@__DIR__) * "/input"
    jerry_inputs = filter(contains(r"\d{2}_jerry"), readdir(input_dir; join=true))
    @compile_workload begin
        for p in jerry_inputs
            m = match(r"(day\d{2})_jerry", basename(p))
            f = getproperty(AoC2024, Symbol(only(m)))
            f(p)
        end
    end
end

function main(args) 
    d = args
    getproperty(AoC2024, Symbol(d))("./input/$(d)_jerry.txt")
end
