use std::{error::Error, ops::IndexMut};

use crate::shared::{dfs, get_in_bound_udlr, in_bounds, str_to_vec_vec};

pub fn solve_str(instr: &str) -> Result<(usize, usize), Box<dyn Error>> {
    let plants = str_to_vec_vec(instr, |c| c);
    let mut visited = vec![vec![false; plants[0].len()]; plants.len()];
    let mut p1 = 0usize;
    let mut p2 = 0usize;
    for r in 0..plants.len() {
        for c in 0..plants[0].len() {
            if visited[r][c] {
                continue;
            }
            let this_plant = plants[r][c];
            let mut this_size = 0usize;
            let mut fences = 0usize;
            // top left corner is 0, 0
            // bottom right corner is nr, nc
            let mut corners = vec![vec![0usize; plants[0].len() + 1]; plants.len() + 1];
            dfs(
                // graph
                &plants,
                // visited
                &mut visited,
                // is visited
                &|vstd, &(r, c)| {
                    let row: &Vec<bool> = &vstd[r];
                    row[c]
                },
                // visit
                &mut |vstd, &(r, c)| {
                    let row: &mut Vec<_> = vstd.index_mut(r);
                    row[c] = true;
                    this_size += 1;
                    fences += [(-1, 0), (0, -1), (0, 1), (1, 0)]
                        .iter()
                        .map(|&(dr, dc)| {
                            if !in_bounds((r, c), (dr, dc), (plants.len(), plants[0].len())) {
                                return 1;
                            }
                            match plants[(r as i32 + dr) as usize][(c as i32 + dc) as usize]
                                == this_plant
                            {
                                true => 0,
                                false => 1,
                            }
                        })
                        .sum::<usize>();
                    // corners
                    for (y, x) in [(r, c), (r + 1, c), (r, c + 1), (r + 1, c + 1)] {
                        match corner_type((y, x), this_plant, &plants, (r, c)) {
                            // very hacky...
                            None => (),
                            Some(0) => {
                                corners[y][x] = 1;
                            }
                            _ => {
                                corners[y][x] += 1;
                            }
                        }
                    }
                    Ok(())
                },
                // current node
                &(r, c),
                // get neighbours
                &|grph, &(r, c)| {
                    get_in_bound_udlr((r, c), (grph.len(), grph[0].len()))
                        .into_iter()
                        .filter(|&(rr, cc)| plants[rr][cc] == this_plant)
                },
            )?;
            let count_corners: usize = corners.iter().map(|row| row.iter().sum::<usize>()).sum();
            p1 += this_size * fences;
            p2 += this_size * count_corners;
        }
    }
    Ok((p1, p2))
}

fn corner_type(
    (y, x): (usize, usize),
    plant: char,
    plants: &Vec<Vec<char>>,
    (r, c): (usize, usize),
) -> Option<u8> {
    // None: not a corner
    // Some(0): corner, not diagonal
    // Some(1): diagonal corner, counting (bottom or top) right
    // Some(2): diagonal corner, counting (top or bottom) left
    // +----------+----------+
    // |          |          |
    // | y-1,x-1  |   y-1,x  |
    // |          |          |
    // +--------(y,x) -------+
    // |          |          |
    // |  y-1,x   |  (y, x)  |
    // |          |          |
    // +----------+----------+
    let answer = match [(-1, -1), (-1, 0), (0, -1), (0, 0)].map(|(dy, dx)| {
        if !in_bounds((y, x), (dy, dx), (plants.len(), plants[0].len())) {
            return false;
        }
        let (yy, xx) = ((y as i32 + dy) as usize, (x as i32 + dx) as usize);
        let result = plants[yy][xx] == plant;
        result
    }) {
        [false, false, false, false] => panic!("no neighbour is this plant?? r{r}c{c} y{y}x{x}"),
        // internal: not corner
        [true, true, true, true] => None,
        // 3v1: corner
        [true, true, true, false] => Some(0),
        [true, true, false, true] => Some(0),
        [true, false, true, true] => Some(0),
        [false, true, true, true] => Some(0),
        [true, false, false, false] => Some(0),
        [false, true, false, false] => Some(0),
        [false, false, true, false] => Some(0),
        [false, false, false, true] => Some(0),
        // 2v2: not corner
        [true, true, false, false] => None,
        [false, true, false, true] => None,
        [true, false, true, false] => None,
        [false, false, true, true] => None,
        // diagonal: corner
        [true, false, false, true] => {
            if c == y {
                Some(1)
            } else {
                Some(2)
            }
        }
        [false, true, true, false] => {
            if c == y {
                Some(1)
            } else {
                Some(2)
            }
        }
    };
    answer
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(
            solve_str(
                "\
AAAA
BBCD
BBCC
EEEC"
            )
            .unwrap(),
            (140, 80)
        );
    }

    #[test]
    fn test2() {
        assert_eq!(
            solve_str(
                "\
OOOOO
OXOXO
OOOOO
OXOXO
OOOOO"
            )
            .unwrap(),
            (772, 436)
        );
    }

    #[test]
    fn test4() {
        assert_eq!(
            solve_str(
                "\
EEEEE
EXXXX
EEEEE
EXXXX
EEEEE"
            )
            .unwrap()
            .1,
            236
        );
    }

    #[test]
    fn test5() {
        assert_eq!(
            solve_str(
                "\
AAAAAA
AAABBA
AAABBA
ABBAAA
ABBAAA
AAAAAA"
            )
            .unwrap()
            .1,
            368
        );
    }

    #[test]
    fn test3() {
        assert_eq!(
            solve_str(
                "\
RRRRIICCFF
RRRRIICCCF
VVRRRCCFFF
VVRCCCJFFF
VVVVCJJCFE
VVIVCCJJEE
VVIIICJJEE
MIIIIIJJEE
MIIISIJEEE
MMMISSJEEE"
            )
            .unwrap(),
            (1930, 1206)
        );
    }
}
