use std::collections::HashSet;

#[derive(Hash, PartialEq, Eq, Clone, Copy)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

pub fn solve(input_filepath: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut map: Vec<Vec<_>> = std::fs::read_to_string(input_filepath)?
        .split('\n')
        .map(|line| line.chars().collect())
        .collect();
    if map[map.len() - 1].len() == 0 {
        map.pop();
    }
    let r = map.iter().position(|row| row.contains(&'^')).unwrap();
    let c = map[r as usize].iter().position(|&c| c == '^').unwrap();
    let path = part1((r, c), &map);
    println!("{}", path.len());
    println!("{}", part2((r, c), &mut map, &path));
    Ok(())
}

fn part1((mut r, mut c): (usize, usize), map: &Vec<Vec<char>>) -> HashSet<(usize, usize)> {
    let mut dir = Dir::Up;
    let mut positions = HashSet::<(usize, usize)>::new();
    positions.insert((r, c));
    loop {
        match move_it(dir, (r, c), map) {
            Some((nd, (nr, nc))) => {
                dir = nd;
                r = nr;
                c = nc;
                positions.insert((r, c));
            }
            None => return positions,
        }
    }
}

fn move_it(
    dir: Dir,
    (r, c): (usize, usize),
    map: &Vec<Vec<char>>,
) -> Option<(Dir, (usize, usize))> {
    let rr = r as i32;
    let cc = c as i32;
    let (nr, nc): (i32, i32) = match dir {
        Dir::Up => (rr - 1, cc),
        Dir::Down => (rr + 1, cc),
        Dir::Left => (rr, cc - 1),
        Dir::Right => (rr, cc + 1),
    };
    if nr < 0 || nr >= map.len() as i32 || nc < 0 || nc >= map[0].len() as i32 {
        return None;
    }
    if map[nr as usize][nc as usize] == '#' {
        let dir = match dir {
            Dir::Up => Dir::Right,
            Dir::Down => Dir::Left,
            Dir::Left => Dir::Up,
            Dir::Right => Dir::Down,
        };
        return Some((dir, (r, c)));
    }
    Some((dir, (nr as usize, nc as usize)))
}

fn part2(
    (r, c): (usize, usize),
    map: &mut Vec<Vec<char>>,
    path: &HashSet<(usize, usize)>,
) -> usize {
    path.iter()
        .map(|&(row, col)| {
            if map[row][col] != '.' {
                return 0;
            }
            map[row][col] = '#';
            let result = if is_loop((r, c), map) { 1 } else { 0 };
            map[row][col] = '.';
            result
        })
        .sum()
}

fn is_loop((mut r, mut c): (usize, usize), map: &Vec<Vec<char>>) -> bool {
    let mut positions = HashSet::<(usize, usize, Dir)>::new();
    positions.insert((r, c, Dir::Up));
    let mut dir = Dir::Up;
    loop {
        match move_it(dir, (r, c), map) {
            Some((nd, (nr, nc))) => {
                if positions.contains(&(nr, nc, nd)) {
                    return true;
                }
                dir = nd;
                r = nr;
                c = nc;
                positions.insert((r, c, dir));
            }
            None => return false,
        }
    }
}
