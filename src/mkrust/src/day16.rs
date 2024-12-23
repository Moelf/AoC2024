use std::{
    collections::{BinaryHeap, HashMap, HashSet},
    error::Error,
};

use crate::shared::{in_bounds, str_to_vec_vec};

type PosAndDir = ((usize, usize), (i8, i8));

struct ReindeerMap {
    map: Vec<Vec<char>>,
    reindeer: PosAndDir,
    end: (usize, usize),
}

impl ReindeerMap {
    fn get_neighbours(&self, (pos, dir): PosAndDir) -> Vec<(PosAndDir, usize)> {
        let mut result = vec![
            ((pos, Self::turn_left(dir)), 1000),
            ((pos, Self::turn_right(dir)), 1000),
        ];
        let (nr, nc) = in_bounds(pos, dir, (self.map.len(), self.map[0].len()))
            .expect("there should be walls");
        if self.map[nr][nc] != '#' {
            result.push((((nr, nc), dir), 1));
        }
        result
    }

    fn turn_left((dr, dc): (i8, i8)) -> (i8, i8) {
        match (dr, dc) {
            (1, 0) => (0, 1),
            (-1, 0) => (0, -1),
            (0, 1) => (-1, 0),
            (0, -1) => (1, 0),
            _ => panic!("invalid direction dr{dr} dc{dc}"),
        }
    }

    fn turn_right(dir: (i8, i8)) -> (i8, i8) {
        Self::turn_left(Self::turn_left(Self::turn_left(dir)))
    }
}

impl From<&Vec<Vec<char>>> for ReindeerMap {
    fn from(map_with_s_e: &Vec<Vec<char>>) -> Self {
        let mut start = (0, 0);
        let mut end = (0, 0);
        for (r, row) in map_with_s_e.iter().enumerate() {
            for (c, &cell) in row.iter().enumerate() {
                if cell == 'S' {
                    start = (r, c);
                } else if cell == 'E' {
                    end = (r, c);
                }
            }
        }
        let mut map = map_with_s_e.clone();
        map[start.0][start.1] = '.';
        map[end.0][end.1] = '.';
        Self {
            map,
            reindeer: (start, (0, 1)),
            end,
        }
    }
}

pub fn solve_str(input: &str) -> Result<(usize, usize), Box<dyn Error>> {
    let map_with_s_e = str_to_vec_vec(input, |c| c);
    let reindeer_map = ReindeerMap::from(&map_with_s_e);
    Ok(solve_p1_then_p2(&reindeer_map))
}

#[derive(Eq, PartialEq)]
struct PosDirAndDistance {
    pos_and_dir: PosAndDir,
    distance: usize,
}

impl Ord for PosDirAndDistance {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other
            .distance
            .cmp(&self.distance)
            .then_with(|| self.pos_and_dir.cmp(&other.pos_and_dir))
    }
}

impl PartialOrd for PosDirAndDistance {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

// reindeer is at S, facing ->
// shortest path to reach E
// each step forward costs 1
// each turn costs 1000
fn solve_p1_then_p2(reindeer_map: &ReindeerMap) -> (usize, usize) {
    // 1 has_dist = { (Sr, Sc, East)=0 }
    // 2 done = {  }
    // 3 from has dist, but are not done, find the one with the smallest value
    // 4 if this is target, we are done. return
    // 5 for each neighbour:
    //     has_dist.insert( neighbour = Dist + dDist )
    // 6 mark this smallest as done
    // 7 go to step3

    // stores (current) smallest distances to ((r, c), (dr, dc))
    let mut dists: HashMap<PosAndDir, usize> = HashMap::from([(reindeer_map.reindeer, 0)]);
    // stores positons that need processing
    let mut queue = BinaryHeap::from([PosDirAndDistance {
        pos_and_dir: reindeer_map.reindeer,
        distance: 0,
    }]);
    // stores done posdirs
    let mut done: HashSet<PosAndDir> = HashSet::new();

    // p2 addition: find ALL best paths
    let mut prevs: HashMap<PosAndDir, HashSet<PosAndDir>> = HashMap::new();

    loop {
        let PosDirAndDistance {
            pos_and_dir,
            distance,
        } = queue.pop().unwrap();
        let (pos, dir) = pos_and_dir;
        if pos == reindeer_map.end {
            let p2 = solve_p2(prevs, (reindeer_map.end, dir));
            return (distance, p2);
        }
        if done.contains(&pos_and_dir) {
            continue;
        }
        for (neighbour, d_dist) in reindeer_map.get_neighbours(pos_and_dir) {
            let new_dist = distance + d_dist;
            if !dists.contains_key(&neighbour) || dists[&neighbour] > new_dist {
                dists.insert(neighbour, new_dist);
                queue.push(PosDirAndDistance {
                    pos_and_dir: neighbour,
                    distance: new_dist,
                });
                prevs.insert(neighbour, HashSet::from([pos_and_dir]));
            }
            else if dists[&neighbour] == new_dist {
                prevs.get_mut(&neighbour).unwrap().insert(pos_and_dir);
            }
        }
        done.insert(pos_and_dir);
    }
}

fn solve_p2(
    prevs: HashMap<PosAndDir, HashSet<PosAndDir>>,
    end: ((usize, usize), (i8, i8)),
) -> usize {
    let mut positions: HashSet<(usize, usize)> = HashSet::new();
    p2recur(&mut positions, end, &prevs);
    positions.len()
}

fn p2recur(
    result_positions: &mut HashSet<(usize, usize)>,
    (pos, dir): PosAndDir,
    prevs: &HashMap<PosAndDir, HashSet<PosAndDir>>,
) {
    result_positions.insert(pos);
    if prevs.contains_key(&(pos, dir)) {
        for &(pp, dd) in prevs[&(pos, dir)].iter() {
            p2recur(result_positions, (pp, dd), prevs);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        let (p1, p2) = solve_str(
            "\
###############
#.......#....E#
#.#.###.#.###.#
#.....#.#...#.#
#.###.#####.#.#
#.#.#.......#.#
#.#.#####.###.#
#...........#.#
###.#.#####.#.#
#...#.....#.#.#
#.#.#.###.#.#.#
#.....#...#.#.#
#.###.#.#.#.#.#
#S..#.....#...#
###############",
        )
        .unwrap();
        assert_eq!(p1, 7036);
        assert_eq!(p2, 45);
    }

    #[test]
    fn test2() {
        let (p1, p2) = solve_str(
            "\
#################
#...#...#...#..E#
#.#.#.#.#.#.#.#.#
#.#.#.#...#...#.#
#.#.#.#.###.#.#.#
#...#.#.#.....#.#
#.#.#.#.#.#####.#
#.#...#.#.#.....#
#.#.#####.#.###.#
#.#.#.......#...#
#.#.###.#####.###
#.#.#...#.....#.#
#.#.#.#####.###.#
#.#.#.........#.#
#.#.#.#########.#
#S#.............#
#################",
        )
        .unwrap();
        assert_eq!(p1, 11048);
        assert_eq!(p2, 64);
    }
}
