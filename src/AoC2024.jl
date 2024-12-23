module AoC2024

export @aoc

using DelimitedFiles

const CI = CartesianIndex

macro aoc(day_num_str)
    d = string(day_num_str)
    day_path = "./input/$(d)_jerry.txt"
    quote
        $day_num_str($day_path)
    end
end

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
    directions = Tuple(CI(i, j) for i in -1:1, j in -1:1)
    cross = fill(CI(0, 0), 4)
    for loc in X_locs, dir in directions
        @. cross = loc + dir * (0:3)
        part1 += _isXMAS(M, cross)
    end

    A_locs = findall(==('A'), M)
    diags = [
        [CI(-1, -1), CI(0, 0), CI(1, 1)],
        [CI(1, -1), CI(0, 0), CI(-1, 1)]
    ]
    mask = fill(CI(0, 0), 3)
    part2 = count(A_locs) do loc
        _iscorssMAS(M, loc, diags, mask)
    end
    part1, part2
end

struct Rule_isless{V}
    firsts::V
    lasts::V
end

function (r::Rule_isless)(x, y)
    idxs = findall(==(x), r.lasts)
    for idx in idxs
        r.firsts[idx] == y && return false
    end
    return true
end

function day05(path)
    rules_str, updates_str = split.(
        split(read(path, String), "\n\n"),
        '\n'; keepempty=false
    )

    rules = split.(rules_str, '|')
    firsts = parse.(Int, first.(rules))
    lasts = parse.(Int, last.(rules))
    updates = [parse.(Int, x) for x in split.(updates_str, ',')]
    rulebook = Rule_isless(firsts, lasts)

    part1 = part2 = 0
    for u in updates
        isordered = issorted(u, lt=rulebook)
        if isordered
            part1 += u[end÷2+1]
        else
            sort!(u, lt=rulebook)
            part2 += u[end÷2+1]
        end
    end
    part1, part2
end

const UP = CI(-1, 0)
const DOWN = CI(1, 0)
const LEFT = CI(0, -1)
const RIGHT = CI(0, 1)
Gturns(d) = d == UP ? RIGHT : d == RIGHT ? DOWN : d == DOWN ? LEFT : UP

function _islooping!(M, guard_pos, guard_facing, tracing=true)
    max_step = prod(size(M))
    Mbounds = CartesianIndices(M)
    i = 0
    while i < max_step
        next_pos = guard_pos + guard_facing
        if next_pos ∉ Mbounds
            return false
        elseif M[next_pos] == '#'
            #turn right
            guard_facing = Gturns(guard_facing)
            continue
        end
        guard_pos = next_pos
        if tracing
            M[guard_pos] = 'X'
        end
        i += 1
    end
    return true
end

function day06(path)
    M = stack(readlines(path); dims=1)
    guard_pos = findfirst(==('^'), M)
    guard_facing = UP

    _islooping!(M, guard_pos, guard_facing)
    path_locs = findall(==('X'), M)
    part1 = length(path_locs)
    part2 = count(path_locs) do loc
        loc == guard_pos && return false
        M[loc] = '#'
        r = _islooping!(M, guard_pos, guard_facing, false)
        M[loc] = '.'
        r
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

function _satisfy_eq_recur(target, nums, has_concat=false)
    num_heads, num_tail = @views nums[begin:end-1], nums[end]
    isempty(num_heads) && return num_tail == target #base case

    d, r = divrem(target, num_tail)
    nd = _ndigits(num_tail)
    if has_concat
        concat_div, contac_rem = divrem(target, 10^nd)
        if contac_rem == num_tail # +, *, || all possible
            return _satisfy_eq_recur(concat_div, num_heads, has_concat) || _satisfy_eq_recur(target - num_tail, num_heads, has_concat) || (iszero(r) && _satisfy_eq_recur(d, num_heads, has_concat))
        end
    end

    if iszero(r) # +, * both possible
        return _satisfy_eq_recur(d, num_heads, has_concat) || _satisfy_eq_recur(target - num_tail, num_heads, has_concat)
    end

    return _satisfy_eq_recur(target - num_tail, num_heads, has_concat) # + only
end

function day07(path)
    part1 = part2 = 0
    for line in readlines(path)
        target, nums... = parse.(Int, split(line, r":\s|\s"))
        part1 += target * _satisfy_eq_recur(target, nums)
        part2 += target * _satisfy_eq_recur(target, nums, true)
    end
    part1, part2
end

function _prop!(M, nodes, loc, delta, k=1)
    Mbounds = CartesianIndices(M)
    while loc in Mbounds
        push!(nodes, loc)
        loc += k * delta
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
            n1 = 2ia - ja
            n2 = 2ja - ia
            if n1 in Mbounds
                push!(p1nodes, n1)
            end
            if n2 in Mbounds
                push!(p1nodes, n2)
            end
            delta = ja - ia
            _prop!(M, p2nodes, ia, delta, 1)
            _prop!(M, p2nodes, ja, delta, -1)
        end
    end
    part1 = length(p1nodes)
    part2 = length(p2nodes)
    part1, part2
end

function _sortnodes!(nodes; contig=false)
    slot_cur = firstindex(nodes)
    file_cur = lastindex(nodes)
    while file_cur > 0
        file_id, file_size = nodes[file_cur]
        if file_id == -1
            file_cur -= 1
            continue
        end

        slot_id, slot_size = nodes[slot_cur]
        if slot_id != -1
            slot_cur += 1
            continue
        end

        if slot_cur > file_cur
            file_cur -= 1
            if !contig
                slot_cur = 1
            end
            continue
        end

        new_slot_size = slot_size - file_size

        if new_slot_size < 0
            slot_cur += 1
            continue
        end

        if iszero(new_slot_size) # swap if fits exactly
            nodes[slot_cur], nodes[file_cur] = nodes[file_cur], nodes[slot_cur]
        else
            nodes[slot_cur] = slot_id => new_slot_size
            nodes[file_cur] = -1 => file_size
            insert!(nodes, slot_cur, file_id => file_size)
        end
        if !contig
            slot_cur = 2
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
    nodes = [(isodd(i) ? (i - 1) ÷ 2 : -1) => M[i] for i in eachindex(M)]
    nodes_single = mapreduce(p -> fill(p[1] => 1, p[2]), vcat, nodes)

    part1 = _sumnodes(_sortnodes!(nodes_single; contig=true))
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
            continue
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
    part1 = sum(length ∘ unique, npeaks)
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

function _find_region!(M, queue, region, explored, seed)
    bounds = CartesianIndices(M)
    plant = M[seed]
    empty!(queue)
    push!(queue, seed)
    empty!(region)
    while !isempty(queue)
        loc = pop!(queue)
        push!(region, loc)
        explored[loc] = true

        for d in (UP, DOWN, LEFT, RIGHT)
            next_loc = loc + d
            next_loc ∉ bounds && continue
            explored[next_loc] && continue
            M[next_loc] != plant && continue
            if next_loc ∉ region
                push!(queue, next_loc)
            end
        end
    end
    return region
end

function _ncorners(region)
    nfences = 0
    nsides = 0
    for loc in region
        Δ = 0
        left_adj = (loc + LEFT) ∈ region
        right_adj = (loc + RIGHT) ∈ region
        down_adj = (loc + DOWN) ∈ region
        up_adj = (loc + UP) ∈ region
        n_adj = left_adj + right_adj + down_adj + up_adj
        nfences += (4 - n_adj)

        lt = (loc + UP + LEFT) ∈ region
        rt = (loc + UP + RIGHT) ∈ region
        ld = (loc + DOWN + LEFT) ∈ region
        rd = (loc + DOWN + RIGHT) ∈ region

        Δ += !lt && (up_adj == left_adj)
        Δ += !rt && (up_adj == right_adj)
        Δ += !ld && (down_adj == left_adj)
        Δ += !rd && (down_adj == right_adj)

        Δ += lt && (!up_adj && !left_adj)
        Δ += rt && (!up_adj && !right_adj)
        Δ += ld && (!down_adj && !left_adj)
        Δ += rd && (!down_adj && !right_adj)

        nsides += Δ
    end
    nfences, nsides
end

function day12(path)
    M = stack(readlines(path); dims=1)
    explored = fill(false, size(M))
    seed = findfirst(iszero, explored)
    queue = CI{2}[]
    region = Set{CI{2}}()
    part1 = part2 = 0
    while !isnothing(seed)
        _find_region!(M, queue, region, explored, seed)
        area = length(region)
        nfences, nsides = _ncorners(region)
        part1 += area * nfences
        part2 += area * nsides
        seed = findnext(!, explored, seed)
    end
    part1, part2
end

function _min_token(AX, AY, BX, BY, PX, PY)
    eq1_mul = AY / AX
    LHS = BX * eq1_mul - BY
    RHS = PX * eq1_mul - PY
    nbf = RHS / LHS
    naf = (PX - BX * nbf) / AX
    na, nb = round(Int, naf), round(Int, nbf)
    if na * AX + nb * BX == PX && na * AY + nb * BY == PY
        return 3na + nb
    else
        0
    end
end

function day13(path)
    m_str = readchomp(path)
    nums = [parse(Int, x.match) for x in eachmatch(r"\d+", m_str)]
    part1 = part2 = 0
    p2_offset = 10000000000000
    for machine in Iterators.partition(nums, 6)
        AX, AY, BX, BY, PX, PY = machine
        part1 += _min_token(AX, AY, BX, BY, PX, PY)
        part2 += _min_token(AX, AY, BX, BY, PX + p2_offset, PY + p2_offset)
    end
    part1, part2
end

function _robot_loc(bot, t, width=101, height=103)
    x, y, vx, vy = bot
    final_x = rem(x + vx * t, width)
    final_x += final_x < 0 ? width : 0
    final_y = rem(y + vy * t, height)
    final_y += final_y < 0 ? height : 0
    return final_x, final_y
end

function _safety_factor(bots, t, width=101, height=103)
    quad1 = quad2 = quad3 = quad4 = 0
    for bot in bots
        final_x, final_y = _robot_loc(bot, t, width, height)
        L = final_x < width ÷ 2
        R = final_x > width ÷ 2
        U = final_y > height ÷ 2
        D = final_y < height ÷ 2
        quad1 += L && U
        quad2 += R && U
        quad3 += R && D
        quad4 += L && D
    end
    return quad1, quad2, quad3, quad4
end

function _variance(xs)
    n = length(xs)
    mean = sum(xs) / n
    return sum((x - mean)^2 for x in xs) / n
end

function day14(path)
    width, height = 101, 103
    bots = map(eachline(path)) do l_str
        Tuple(parse(Int, x.match) for x in eachmatch(r"-?\d+", l_str))
    end
    part1 = prod(_safety_factor(bots, 100))
    part2 = findmax(t -> _variance(_safety_factor(bots, t)), 1:width*height)[2]
    part1, part2
end

_group_movable(M, group, dir) = all(loc -> M[loc+dir] != '#', group)

function _other_half(M, loc)
    if M[loc] == '['
        loc + RIGHT
    elseif M[loc] == ']'
        loc + LEFT
    end
end

function _move_boxes!(M, loc, dir, wide)
    group = Set{CI{2}}()
    queue = [loc + dir]
    while !isempty(queue)
        next_loc = pop!(queue)
        if next_loc in group
            continue
        end
        push!(group, next_loc)
        if wide
            push!(queue, _other_half(M, next_loc))
            if M[next_loc+dir] in ('[', ']')
                push!(queue, next_loc + dir)
            end
        elseif !wide && M[next_loc+dir] == 'O'
            push!(queue, next_loc + dir)
        end
    end

    if _group_movable(M, group, dir)
        coords = collect(group)
        overlay = M[coords]
        M[coords] .= '.'
        M[coords.+dir] .= overlay
        M[loc] = '.'
        M[loc+dir] = '@'
        return loc + dir
    else
        return loc
    end
end

function _try_move!(M, loc, dir, wide)
    next_loc = loc + dir
    if M[next_loc] == '.' # space
        M[next_loc] = '@'
        M[loc] = '.'
        return next_loc
    elseif M[next_loc] == '#' # wall
        return loc
    else # box
        return _move_boxes!(M, loc, dir, wide)
    end
end

Gdirs(d) = d == '^' ? UP : d == '>' ? RIGHT : d == 'v' ? DOWN : LEFT

function _gps_sum(M, insts, char, wide)
    bot_loc = findfirst(==('@'), M)
    for instruc in insts
        dir = Gdirs(instruc)
        bot_loc = _try_move!(M, bot_loc, dir, wide)
    end
    box_locs = findall(==(char), M)
    sum(100(loc[1] - 1) + loc[2] - 1 for loc in box_locs)
end

function day15(path)
    map_str, inst_str = split(readchomp(path), "\n\n")
    insts = replace(inst_str, '\n' => "")

    M = stack(split(map_str); dims=1)
    part1 = _gps_sum(M, insts, 'O', false)

    M2 = stack(split(replace(map_str, "#" => "##", "O" => "[]", "." => "..", "@" => "@.")); dims=1)
    part2 = _gps_sum(M2, insts, '[', true)

    part1, part2
end

function _DFS_maze(M, start_loc, end_loc)
    routes = [([start_loc], typemax(Int))]
    visited = Dict((start_loc, RIGHT) => 0)
    queue = [(start_loc, [start_loc], 0, RIGHT)]

    while !isempty(queue)
        loc, history, curr_score, curr_dir = popfirst!(queue)
        if loc == end_loc
            push!(routes, (history, curr_score))
            continue
        end
        if (loc, curr_dir) in keys(visited) && visited[(loc, curr_dir)] < curr_score
            continue
        end
        visited[(loc, curr_dir)] = curr_score
        nbranch = 0 # if already branched out, copy history
        for d in (UP, DOWN, LEFT, RIGHT)
            d == curr_dir && continue
            d == -curr_dir && continue
            new_loc = loc + d
            if M[new_loc] != '#' && new_loc ∉ history
                new_history = nbranch > 0 ? copy(history) : history
                nbranch += 1
                push!(queue, (loc, new_history, curr_score + 1000, d))
            end
        end
        d = curr_dir
        new_loc = loc + d
        if M[new_loc] != '#' && new_loc ∉ history
            new_history = nbranch > 0 ? copy(history) : history
            nbranch += 1
            push!(queue, (new_loc, push!(new_history, new_loc), curr_score + 1, d))
        end
    end
    routes
end

function day16(path)
    M = stack(readlines(path); dims=1)
    start_loc = findfirst(==('S'), M)
    end_loc = findfirst(==('E'), M)

    routes = _DFS_maze(M, start_loc, end_loc)
    part1 = minimum(last, routes)
    best_routes = filter(r -> r[2] == part1, routes)
    part2 = length(unique(mapreduce(first, vcat, best_routes)))
    part1, part2
end

function _combo(oprand, A, B, C)
    if oprand <= 3
        oprand
    elseif oprand == 4
        A
    elseif oprand == 5
        B
    else
        C
    end
end

function _dv(oprand, regA, regB, regC)
    denom = 2^_combo(oprand, regA, regB, regC)
    return trunc(Int, regA / denom)
end

function _exe_machine(regA, regB, regC, prog)
    N = length(prog)
    pointer = 0
    outs = Int[]
    while pointer < N
        opcode, oprand = prog[pointer+1], prog[pointer+2]
        jumped = false
        if opcode == 0 #adv
            regA = _dv(oprand, regA, regB, regC)
        elseif opcode == 1 #bxl
            regB = xor(regB, oprand)
        elseif opcode == 2 #bst
            regB = mod(_combo(oprand, regA, regB, regC), 8)
        elseif opcode == 3 #jnz
            if regA != 0
                pointer = oprand
                jumped = true
            end
        elseif opcode == 4 #bxc
            regB = xor(regB, regC)
        elseif opcode == 5 #out
            push!(outs, mod(_combo(oprand, regA, regB, regC), 8))
            if length(outs) >= N
                break
            end
        elseif opcode == 6 #bdv
            regB = _dv(oprand, regA, regB, regC)
        elseif opcode == 7 #cdv
            regC = _dv(oprand, regA, regB, regC)
        end

        if !jumped
            pointer += 2
        end
    end
    outs
end

function day17(path)
    reg_str, prog_str = split(readchomp(path), "\n\n")
    regA, regB, regC = (parse(Int, x.match) for x in eachmatch(r"\d+", reg_str))
    prog = [parse(Int, x.match) for x in eachmatch(r"\d+", prog_str)]
    outs = _exe_machine(regA, regB, regC, prog)
    part1 = join(outs, ',')

    regA = 0
    last_n = 0
    N = length(prog)
    # search one digit at a time from the end
    for last_n in 0:N-1
        regA *= 8 # one more digit
        for offset in 0:7
            temp = regA + offset
            try_out = _exe_machine(temp, regB, regC, prog)
            if try_out[end-last_n] == prog[end-last_n]
                regA = temp
                break
            end
        end
    end
    part1, regA
end

function _find_exit(M, queue, visited)
    bound = CartesianIndices(M)
    exit_pos = last(bound)
    while !isempty(queue)
        pos, steps = popfirst!(queue)

        curr_min = visited[pos]
        if steps >= curr_min
            continue
        end
        visited[pos] = steps
        pos == exit_pos && break

        for d in (UP, DOWN, LEFT, RIGHT)
            next_pos = pos + d
            next_pos ∉ bound && continue
            M[next_pos] && continue
            push!(queue, (next_pos, steps + 1))
        end
    end
    visited[exit_pos]
end

function _reset!(queue, visited, start_pos)
    fill!(visited, typemax(Int))
    empty!(queue)
    push!(queue, (start_pos, 0))
end

function _fillto!(M, bytes, bi_end)
    fill!(M, false)
    for (x, y) in @view(bytes[begin:bi_end])
        M[y+1, x+1] = true
    end
end

function day18(path)
    bytes = [parse.(Int, nums) for nums in split.(eachline(path), ',')]
    M = fill(false, 71, 71)
    bound = CartesianIndices(M)
    start_pos = first(bound)
    _fillto!(M, bytes, 1024)

    queue = [(start_pos, 0)]
    visited = fill(typemax(Int), size(M))

    part1 = _find_exit(M, queue, visited)

    # bisect
    bi_start = 1025
    bi_end = lastindex(bytes)
    while bi_start != bi_end
        i = (bi_start + bi_end) ÷ 2
        _reset!(queue, visited, start_pos)
        _fillto!(M, bytes, i)
        isblocked = _find_exit(M, queue, visited) == typemax(Int)
        if isblocked
            bi_end = i
        else
            bi_start = i + 1
        end
    end
    part2 = join(bytes[bi_start], ',')
    part1, part2
end

#https://julialang.zulipchat.com/#narrow/channel/469479-advent-of-code-.282024.29/topic/Day.2019/near/489968412
function _ispossible(design, towels)
    ncombos = fill(0, length(design) + 1) # n combos made it to n-th index
    ncombos[1] = 1
    for n in eachindex(design)
        ncomb = ncombos[n]
        ncomb == 0 && continue # no combo can get here
        design_slice = @view design[n:end]
        for towel in towels
            towel_len = length(towel)
            if startswith(design_slice, towel)
                ncombos[n+towel_len] += ncomb
            end
        end
    end
    ncombos[end]
end

function day19(path)
    towel_str, design_str = split(readchomp(path), "\n\n")
    towels = split(towel_str, ", ")
    designs = split(design_str, '\n')
    part1 = part2 = 0
    for design in designs
        nways = _ispossible(design, towels)
        part1 += nways > 0
        part2 += nways
    end
    part1, part2
end

function _cheat(normal_track, t1, t2)
    c1 = c2 = 0
    fi = firstindex(normal_track)
    li = lastindex(normal_track)
    for i in fi:li-102
        start = normal_track[i]
        for j in i+102:li
            nom_distance = j - i
            landing = normal_track[j]
            man_distance = sum(abs, (landing - start).I)
            saving = nom_distance - man_distance >= 100
            !saving && continue
            c1 += man_distance <= t1
            c2 += man_distance <= t2
        end
    end
    return c1, c2
end

function day20(path)
    M = stack(readlines(path); dims=1)
    prev_pos = start_pos = findfirst(==('S'), M)
    normal_track = [start_pos]
    while M[start_pos] != 'E'
        for d in (UP, DOWN, LEFT, RIGHT)
            next_pos = start_pos + d
            (next_pos == prev_pos || M[next_pos] == '#') && continue
            push!(normal_track, next_pos)
            prev_pos, start_pos = start_pos, next_pos
            break
        end
    end
    _cheat(normal_track, 2, 20)
end


function _proc_secret(num)
    num1 = num * 64
    num ⊻= num1
    num = mod(num, 16777216)

    num2 = num ÷ 32
    num ⊻= num2
    num = mod(num, 16777216)

    num3 = num * 2048
    num ⊻= num3
    num = mod(num, 16777216)
end

function _find_price(num, seq, diff, prices, one_price)
    N = lastindex(diff)
    seq[begin] = rem(num, 10)
    for i in 1:N
        num = _proc_secret(num)
        i1 = rem(num, 10)
        seq[i+1] = i1
        diff[i] = i1 - seq[i]
    end
    for j in 4:N
        changes = hash(@view diff[j-3:j])
        if changes ∉ one_price
            push!(one_price, changes)
            P = seq[j+1]
            prices[changes] = get(prices, changes, 0) + P
        end
    end
    empty!(one_price)
    return num
end

function day22(path)
    nums = parse.(Int, split(readchomp(path)))
    N = 2000
    seq = fill(0, N+1)
    diff = similar(seq, N)
    prices = Dict(UInt64(0) => 0)
    one_price = Set(UInt64(0))
    part1 = 0
    for num in nums
        part1 += _find_price(num, seq, diff, prices, one_price)
    end
    part2 = maximum(values(prices))
    part1, part2
end

function _build_LAN(path)
    lines = split.(eachline(path), '-')
    computers = unique!(vcat(first.(lines), last.(lines)))
    connections = Set((("", ""),))
    for L in lines
        l,r = L
        push!(connections, (l, r))
        push!(connections, (r, l))
    end
    return computers, connections
end

function _all_connected(c, LAN, connections)
    for c2 in LAN
        (c, c2) ∉ connections && return false
    end
    return true
end

function day23(path)
    computers, connections = _build_LAN(path)

    part1 = 0
    for i in eachindex(computers)
        ci = computers[i]
        for j in i+1:lastindex(computers)
            ji = computers[j]
            (ci, ji) ∉ connections && continue
            for k in j+1:lastindex(computers)
                ki = computers[k]
                if (ji, ki) ∈ connections && (ci, ki) ∈ connections
                    if startswith(ci, "t") || startswith(ji, "t") || startswith(ki, "t")
                        part1 += 1
                    end
                end
            end
        end
    end

    cliques = [Set([c]) for c in computers]
    for CLI in cliques
        @label retry
        for c in computers
            c ∈ CLI && continue
            if _all_connected(c, CLI, connections)
                push!(CLI, c)
                @goto retry
            end
        end
    end
    clique_idx = findmax(length, cliques)[2]
    part2 = join(sort!(collect(cliques[clique_idx])), ',')

    part1, part2
end

# include("./precompile.jl")
end
