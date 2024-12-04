module AoC2024

using DelimitedFiles
const CI = CartesianIndex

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

function _issafe(row)
    sorted = issorted(row) || issorted(row, rev=true)
    _min, _max = extrema(abs, diff(row))
    return sorted && _min > 0 && _max < 4
end

function _damp(row)
    bools = map(eachindex(row)) do i
        _issafe(@view row[[begin:i-1; i+1:end]])
    end
    any(bools)
end

function day02(path)
    str_lines = split.(eachline(path), ' ')
    lines = [parse.(Int, l) for l in str_lines]
    part1 = count(_issafe, lines)
    part2 = count(_damp, lines)
    println(part1)
    println(part2)
end

function day03(path)
    re = r"mul\((\d{1,3}),(\d{1,3})\)|do\(\)|don't\(\)"
    part1 = part2 = 0
    enabled = true
    for l in eachline(path), p in eachmatch(re, l)
        if p.match == "do()"
            enabled = true
        elseif p.match == "don't()"
            enabled = false
        else
            d1, d2 = p.captures
            num = parse(Int, d1) * parse(Int, d2)
            part1 += num
            part2 += num * enabled
        end
    end
    println(part1)
    println(part2)
end

allassigned(M, locs) = all(isassigned.(Ref(M), locs))

_isXMAS(M, locs)  = allassigned(M, locs) && M[locs] == collect("XMAS")

function _iscorssMAS(M, loc)
    diags = [
        [CI(-1, -1), CI(0,0),  CI(1, 1)],
        [CI(1, -1), CI(0,0),  CI(-1, 1)]
    ]
    n = count(diags) do line
        mask = loc .+ line
        allassigned(M, mask) && sort(M[mask]) == ['A', 'M', 'S']
    end
    return n >= 2
end

function day04(path)
    M = stack(readlines(path); dims=1)

    part1 = 0
    X_locs = findall(==('X'), M)
    directions = Tuple(CI(i,j) for i in -1:1, j in -1:1)
    for loc in X_locs, dir in directions
        part1 += _isXMAS(M, loc .+ dir .* (0:3))
    end

    A_locs = findall(==('A'), M)
    part2 = count(A_locs) do loc
        _iscorssMAS(M, loc)
    end
    println(part1)
    println(part2)
end

end
