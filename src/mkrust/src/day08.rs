use std::collections::{HashMap, HashSet};

pub fn solve(input_filepath: &str) -> Result<(), Box<dyn std::error::Error>> {
    let instr = std::fs::read_to_string(input_filepath)?;
    solve_str(&instr)
}

fn solve_str(instr: &str) -> Result<(), Box<dyn std::error::Error>> {
    let map: Vec<Vec<_>> = instr
        .trim()
        .split('\n')
        .map(|line| line.chars().collect())
        .collect();
    let nr = map.len();
    let nc = map[0].len();
    let antennae = get_antennae(&map);
    println!("{}", part1(&antennae, (nr, nc)));
    println!("{}", part2(&antennae, (nr, nc)));
    Ok(())
}

fn part2(antennae: &HashMap<char, Vec<(usize, usize)>>, (nr, nc): (usize, usize)) -> usize {
    let mut antinodes: HashSet<(usize, usize)> = HashSet::new();
    antennae.iter().for_each(|(_, pos)| {
        pos.iter().enumerate().for_each(|(i, &(r1, c1))| {
            pos.iter().skip(i + 1).for_each(|&(r2, c2)| {
                get_all_in_line(&mut antinodes, (r1, c1), (r2, c2), (nr, nc));
            });
        });
    });
    antinodes.len()
}

fn get_all_in_line(
    antinodes: &mut HashSet<(usize, usize)>,
    (r1, c1): (usize, usize),
    (r2, c2): (usize, usize),
    (nr, nc): (usize, usize),
) {
    let r1 = r1 as i32;
    let c1 = c1 as i32;
    let r2 = r2 as i32;
    let c2 = c2 as i32;
    let dr = r2 - r1;
    let dc = c2 - c1;
    let fac = gcd(dr.abs() as u32, dc.abs() as u32);
    let dr = dr / fac as i32;
    let dc = dc / fac as i32;
    let mut r = r1;
    let mut c = c1;
    while in_bounds((r, c), (nr, nc)) {
        antinodes.insert((r as usize, c as usize));
        r -= dr;
        c -= dc;
    }
    r = r1;
    c = c1;
    while in_bounds((r, c), (nr, nc)) {
        antinodes.insert((r as usize, c as usize));
        r += dr;
        c += dc;
    }
}

fn gcd(x: u32, y: u32) -> u32 {
    if x < y {
        return gcd(y, x);
    }
    if y == 0 {
        return x;
    }
    gcd(y, x - y)
}

fn part1(antennae: &HashMap<char, Vec<(usize, usize)>>, (nr, nc): (usize, usize)) -> usize {
    let mut antinodes: HashSet<(usize, usize)> = HashSet::new();
    antennae.iter().for_each(|(_, pos)| {
        pos.iter().enumerate().for_each(|(i, &(r1, c1))| {
            let r1 = r1 as i32;
            let c1 = c1 as i32;
            pos.iter().skip(i + 1).for_each(|&(r2, c2)| {
                let r2 = r2 as i32;
                let c2 = c2 as i32;
                let dr = r2 - r1;
                let dc = c2 - c1;
                let r3 = r2 + dr;
                let c3 = c2 + dc;
                if in_bounds((r3, c3), (nr, nc)) {
                    antinodes.insert((r3 as usize, c3 as usize));
                }
                let r4 = r1 - dr;
                let c4 = c1 - dc;
                if in_bounds((r4, c4), (nr, nc)) {
                    antinodes.insert((r4 as usize, c4 as usize));
                }
            })
        })
    });
    antinodes.len()
}

fn in_bounds((r, c): (i32, i32), (nr, nc): (usize, usize)) -> bool {
    0 <= r && r < (nr as i32) && 0 <= c && c < (nc as i32)
}

fn get_antennae(map: &Vec<Vec<char>>) -> HashMap<char, Vec<(usize, usize)>> {
    let mut result = HashMap::new();
    map.iter().enumerate().for_each(|(r, row)| {
        row.iter().enumerate().for_each(|(c, &cell)| {
            if cell == '.' {
                return;
            }
            result.entry(cell).or_insert_with(Vec::new).push((r, c));
        });
    });
    result
}
