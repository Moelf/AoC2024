use std::collections::HashSet;

use crate::shared::in_bounds;

pub fn solve(input_filepath: &str) -> Result<(), Box<dyn std::error::Error>> {
    let (p1, p2) = solve_str(&std::fs::read_to_string(input_filepath)?)?;
    println!("{}\n{}", p1, p2);
    Ok(())
}

fn solve_str(instr: &str) -> Result<(usize, usize), Box<dyn std::error::Error>> {
    let map = crate::shared::str_to_vec_vec(instr, |c| c.to_digit(10).unwrap() as u8);
    let mut part1result = 0usize;
    let mut part2result = 0usize;
    (0..map.len()).for_each(|r| {
        (0..map[r].len()).for_each(|c| {
            if map[r][c] == 0 {
                let mut summits = HashSet::new();
                let mut paths = 0;
                dfs(
                    &map,
                    &mut summits,
                    &mut HashSet::new(),
                    &mut paths,
                    (r as i32, c as i32),
                    0,
                );
                part1result += summits.len();
                part2result += paths;
            }
        });
    });
    Ok((part1result, part2result))
}

// summits: position of reachable 9
fn dfs(
    map: &Vec<Vec<u8>>,
    summits: &mut HashSet<(usize, usize)>,
    visited: &mut HashSet<(usize, usize)>,
    paths: &mut usize,
    (r, c): (i32, i32),
    look_for: u8,
) {
    // in_bounds sig change
    // backwards compat fix. don't want to bother rewriting the whole thing
    if !in_bounds((r as usize, c as usize), (0, 0), (map.len(), map[0].len())) {
        return;
    }
    let (r, c) = (r as usize, c as usize);
    let height_here = map[r][c];
    if height_here != look_for {
        return;
    }

    // -- code removed for part 2
    // if visited.contains(&(r, c)) {
    //     return;
    // }
    // visited.insert((r, c));

    if height_here == 9 {
        summits.insert((r, c));
        *paths += 1;
        return;
    }
    for (dr, dc) in [(-1, 0), (0, -1), (0, 1), (1, 0)] {
        let nr = (r as i32) + dr;
        let nc = (c as i32) + dc;
        dfs(map, summits, visited, paths, (nr, nc), look_for + 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(
            solve_str(
                "\
0123
1234
8765
9876"
            )
            .unwrap().0,
            1
        );
    }
    #[test]
    fn test2() {
        assert_eq!(
            solve_str(
                "\
89010123
78121874
87430965
96549874
45678903
32019012
01329801
10456732"
            )
            .unwrap(),
            (36, 81)
        );
    }
}
