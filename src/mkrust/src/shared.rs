use std::error::Error;

pub fn str_to_vec_vec<T>(instr: &str, map_char: impl Fn(char) -> T) -> Vec<Vec<T>> {
    instr
        .trim()
        .split('\n')
        .map(|line| line.chars().map(&map_char).collect())
        .collect()
}

pub fn in_bounds(
    (r, c): (usize, usize),
    (dr, dc): (i8, i8),
    (nr, nc): (usize, usize),
) -> Option<(usize, usize)> {
    let (rr, cc) = (r as i32 + i32::from(dr), c as i32 + i32::from(dc));
    if 0 <= rr && (rr as usize) < nr && 0 <= cc && (cc as usize) < nc {
        Some((rr as usize, cc as usize))
    } else {
        None
    }
}

pub fn solve(
    input_filepath: &str,
    solve_str: impl Fn(&str) -> Result<(usize, usize), Box<dyn Error>>,
) -> Result<(), Box<dyn Error>> {
    let (p1, p2) = solve_str(std::fs::read_to_string(input_filepath)?.trim())?;
    println!("{p1}\n{p2}");
    Ok(())
}

pub fn dfs<TGraph, TVisited, TNode, TNeighbours: IntoIterator<Item = TNode>>(
    g: &TGraph,
    visited: &mut TVisited,
    is_visited: &impl Fn(&TVisited, &TNode) -> bool,
    visit: &mut impl FnMut(&mut TVisited, &TNode) -> Result<(), Box<dyn Error>>,
    node: &TNode,
    get_neighbours: &impl Fn(&TGraph, &TNode) -> TNeighbours,
) -> Result<(), Box<dyn Error>> {
    if is_visited(visited, node) {
        return Ok(());
    }
    visit(visited, node)?;
    for n in get_neighbours(g, node) {
        dfs(g, visited, is_visited, visit, &n, get_neighbours)?;
    }
    Ok(())
}

pub fn get_in_bound_udlr(
    (r, c): (usize, usize),
    (nr, nc): (usize, usize),
) -> impl IntoIterator<Item = (usize, usize)> {
    [(-1, 0), (0, -1), (0, 1), (1, 0)]
        .iter()
        .filter_map(move |&(dr, dc)| in_bounds((r, c), (dr, dc), (nr, nc)))
}
