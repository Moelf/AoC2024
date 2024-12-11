module AoC2024

using DelimitedFiles

const CI = CartesianIndex

function day01(path)
    M = readdlm(path, Int)
    col1, col2 = eachcol(M)
    part1 = sum(abs, sort(col1) .- sort(col2))
    countmap = Dict(x => count(==(x), col2) for x in unique(col2))
    part2 = sum(x * get(countmap, x, 0) for x in col1)
    part1, part2
end

function _issafe(row)
    sorted = issorted(row) || issorted(row, rev=true)
    sorted || return false
    _min, _max = extrema(abs, diff(row))
    return _min > 0 && _max < 4
end

function _damp(row)
    any(eachindex(row)) do i
        _issafe(@view row[[begin:i-1; i+1:end]])
    end
end

function day02(path)
    str_lines = split.(eachline(path), ' ')
    lines = [parse.(Int, l) for l in str_lines]
    part1 = count(_issafe, lines)
    part2 = count(_damp, lines)
    part1, part2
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
    part1, part2
end

allin(M, locs) = all(in(CartesianIndices(M)), locs)

const XMAS = ['X', 'M', 'A', 'S']
_isXMAS(M, locs) = @views allin(M, locs) && M[locs] == XMAS

const SAM = ['S', 'A', 'M']
const MAS = ['M', 'A', 'S']

function _iscorssMAS(M, loc, diags, mask)
    n = count(diags) do line
        @. mask = loc + line
        @views allin(M, mask) && (M[mask] == MAS || M[mask] == SAM)
    end
    return n >= 2
end

function day04(path)
    M = stack(readlines(path); dims=1)

    part1 = 0
    X_locs = findall(==('X'), M)
    directions = Tuple(CI(i,j) for i in -1:1, j in -1:1)
    cross = fill(CI(0,0), 4)
    for loc in X_locs, dir in directions
        @. cross = loc + dir * (0:3)
        part1 += _isXMAS(M, cross)
    end

    A_locs = findall(==('A'), M)
    diags = [
        [CI(-1, -1), CI(0,0),  CI(1, 1)],
        [CI(1, -1), CI(0,0),  CI(-1, 1)]
    ]
    mask = fill(CI(0,0), 3)
    part2 = count(A_locs) do loc
        _iscorssMAS(M, loc, diags, mask)
    end
    part1, part2
end

function _reorder!(updates, rules)
    isordered = true
    @label retry
    for (i, u) in enumerate(updates)
        related_rules = rules[last.(rules) .== u]
        for j in i+1:lastindex(updates), r in related_rules
            if updates[j] == first(r)
                # swap them
                isordered = false
                updates[j], updates[i] = updates[i], updates[j]
                @goto retry
            end
        end
    end
    return isordered
end

function day05(path)
    rules_str, updates_str = split.(
        split(read(path, String), "\n\n"),
        '\n'; keepempty=false
        )

    rules = split.(rules_str, '|')
    updates = split.(updates_str, ',')
    part1 = part2 = 0
    for u in updates
        mid = parse(Int, u[end÷2+1])
        isordered = _reorder!(u, rules)
        newmid = parse(Int, u[end÷2+1])
        if isordered
            part1 += mid
        else
            part2 += newmid
        end
    end
    part1, part2
end

const UP = CI(-1, 0)
const DOWN = CI(1, 0)
const LEFT = CI(0, -1)
const RIGHT = CI(0, 1)
const Gturns = Dict(UP => RIGHT, RIGHT => DOWN, DOWN => LEFT, LEFT => UP)

function _islooping!(M, guard_pos, guard_facing)
    max_step = prod(size(M))
    Mbounds = CartesianIndices(M)
    i = 0
    while i < max_step
        next_pos = guard_pos + guard_facing
        if next_pos ∉ Mbounds
            return false
        elseif M[next_pos] == '#'
            #turn right
            guard_facing = Gturns[guard_facing]
            continue
        end
        guard_pos = next_pos
        M[guard_pos] = 'X'
        i += 1
    end
    return true
end

function day06(path)
    M = stack(readlines(path); dims=1)
    M_copy = copy(M)
    guard_pos = findfirst(==('^'), M)
    guard_facing = UP

    _islooping!(M_copy, guard_pos, guard_facing)
    path_locs = findall(==('X'), M_copy)
    part1 = length(path_locs)
    part2 = count(path_locs) do loc
        loc == guard_pos && return false
        M_copy .= M
        M_copy[loc] = '#'
        _islooping!(M_copy, guard_pos, guard_facing)
    end
    part1, part2
end

function _ndigits(num)
    ndigits = 1
    while true
        num ÷= 10
        iszero(num) && break
        ndigits += 1
    end
    return ndigits
end

_concat(r, num) = r * 10^_ndigits(num) + num

function _eval(nums, op_seq)
    r = first(nums)
    for i in eachindex(op_seq)
        next_op = op_seq[i]
        next_num = nums[i+1]
        if next_op == :+
            r += next_num
        elseif next_op == :*
            r *= next_num
        elseif next_op == :||
            r = _concat(r, next_num)
        end
    end
    return r
end

function _satisfy_eq(target, nums, ops)
    op_seq = Iterators.product(fill(ops, length(nums) - 1)...)
    return any(_eval(nums, op) == target for op in op_seq)
end

function day07(path)
    part1 = part2 = 0
    for line in readlines(path)
        target, nums... = parse.(Int, split(line, r":\s|\s"))
        part1 += target * _satisfy_eq(target, nums, (:+, :*))
        part2 += target * _satisfy_eq(target, nums, (:+, :*, :||))
    end
    part1, part2
end

function _prop!(M, nodes, loc, delta, k = 1)
    Mbounds = CartesianIndices(M)
    while loc in Mbounds
        loc += k*delta
        push!(nodes, loc)
    end
end

function day08(path)
    M = stack(readlines(path); dims=1)
    Mbounds = CartesianIndices(M)
    all_freqs = unique(filter(!=('.'), M))
    p1nodes = Set{CI{2}}()
    p2nodes = Set{CI{2}}()
    for f in all_freqs
        antenas = findall(==(f), M)
        for i in eachindex(antenas), j in i+1:lastindex(antenas)
            ia, ja = antenas[i], antenas[j]
            delta = ja - ia
            push!(p1nodes, ia - delta)
            push!(p1nodes, ja + delta)
            _prop!(M, p2nodes, ia, delta, 1)
            _prop!(M, p2nodes, ja, delta, -1)
        end
    end
    part1 = count(in(Mbounds), p1nodes)
    part2 = count(in(Mbounds), p2nodes)
    part1, part2
end

function _sortnodes!(nodes; contig = false)
    slot = 1
    @label reset
    for node_idx in reverse(eachindex(nodes))
        node_id, node_size = nodes[node_idx]
        node_id == -1 && continue
        slot = findnext(node -> node[1]<0 && node[2]>=node_size, nodes, !contig ? 1 : slot)
        if slot > node_idx
            contig && break
            continue
        end
        slot_id, slot_size = nodes[slot]
        new_slot_size = slot_size - node_size
        if iszero(new_slot_size) # swap if fits exactly
            nodes[slot], nodes[node_idx] = nodes[node_idx], nodes[slot]
        else
            nodes[slot] = slot_id => new_slot_size
            nodes[node_idx] = -1 => node_size
            insert!(nodes, slot, node_id => node_size)
        end
        if !contig
            @goto reset
        end
    end
    nodes
end

function _sumnodes(nodes)
    r = len = 0
    for node in nodes
        node_id, node_size = node
        for _ in 1:node_size
            r += len * node_id * (node_id > 0)
            len += 1
        end
    end
    r
end

function day09(path)
    M = parse.(Int, collect(readchomp(path)))
    # id => length
    nodes = [(isodd(i) ? (i-1)÷2 : -1) => M[i] for i in eachindex(M)]
    nodes_single = mapreduce(p -> fill(p[1]=>1, p[2]), vcat, nodes)

    part1 = _sumnodes(_sortnodes!(nodes_single; contig = true))
    part2 = _sumnodes(_sortnodes!(nodes))
    part1, part2
end

function _findtrail(M, pos)
    npeak = CI{2}[]
    seen = [pos]
    bound = CartesianIndices(M)
    while !isempty(seen)
        pos = pop!(seen)
        pos_height = M[pos]
        if pos_height == 9
            push!(npeak, pos)
        end
        for d in (UP, DOWN, LEFT, RIGHT)
            next_pos = pos + d
            next_pos ∉ bound && continue
            M[next_pos] != pos_height + 1 && continue
            push!(seen, next_pos)
        end
    end
    npeak
end

function day10(path)
    M = parse.(Int, stack(readlines(path); dims=1))
    trail_heads = findall(iszero, M)
    npeaks = _findtrail.(Ref(M), trail_heads)
    part1 = sum(length∘unique, npeaks)
    part2 = sum(length, npeaks)
    part1, part2
end

function stone_count(stone_num, nblinks, cache)
    get!(cache, (stone_num, nblinks)) do
        iszero(nblinks) && return 1
        if iszero(stone_num)
            return stone_count(1, nblinks - 1, cache)
        end
        nd = _ndigits(stone_num)
        if isodd(nd)
            return stone_count(stone_num * 2024, nblinks - 1, cache)
        else
            left, right = divrem(stone_num, 10^(nd ÷ 2))
            return stone_count(left, nblinks - 1, cache) + stone_count(right, nblinks - 1, cache)
        end
    end
end

function day11(path)
    stones = parse.(Int, split(readchomp(path)))
    STONE_CACHE = Dict((1, 0) => 1)

    part1 = sum(stones) do stone_num
        stone_count(stone_num, 25, STONE_CACHE)
    end
    part2 = sum(stones) do stone_num
        stone_count(stone_num, 75, STONE_CACHE)
    end
    part1, part2
end

include("./precompile.jl")
end
