module AoC2024

using DelimitedFiles

function countmap(xs)
   Dict(
       x => count(==(x), xs) for x in unique(xs)
    )
end

function day01(path)
    M = readdlm(path, Int)
    col1, col2 = eachcol(M)
    part1 = sum(abs, sort(col1) .- sort(col2))
    cm = countmap(col2)
    part2 = sum(x * get(cm, x, 0) for x in col1)
    println(part1)
    println(part2)
end

end
