use std::{error::Error, fmt::Display};

use crate::shared::{in_bounds, str_to_vec_vec};

struct Robot {
    r: usize,
    c: usize,
}

fn dir_to_dr_dc(dir: char) -> Result<(i32, i32), String> {
    match dir {
        '>' => Ok((0, 1)),
        '<' => Ok((0, -1)),
        '^' => Ok((-1, 0)),
        'v' => Ok((1, 0)),
        _ => Err("unknown direction".to_owned()),
    }
}

impl Robot {
    fn try_move(&mut self, warehouse: &mut Vec<Vec<char>>, dir: char) -> Result<(), String> {
        let (dr, dc) = dir_to_dr_dc(dir)?;
        let (nr, nc) = (self.r as i32 + dr, self.c as i32 + dc);
        if nr < 0 || nc < 0 {
            return Err(String::from("robot shouldn't be at edge"));
        }
        let (nr, nc) = (nr as usize, nc as usize);
        move_warehouse(warehouse, (nr, nc), (dr, dc))?;
        assert!(warehouse[nr][nc] == '.');
        self.r = nr;
        self.c = nc;
        Ok(())
    }
}

fn move_warehouse(
    warehouse: &mut Vec<Vec<char>>,
    (r, c): (usize, usize),
    (dr, dc): (i32, i32),
) -> Result<(), String> {
    if let None = in_bounds((r, c), (0, 0), (warehouse.len(), warehouse[0].len())) {
        return Err(String::from("not in bounds"));
    }
    let thing_here = warehouse[r][c];
    match thing_here {
        '#' => Err(String::from("can't move wall")),
        '.' => Ok(()),
        'O' => {
            // try to move the next thing
            let Some((nr, nc)) = in_bounds((r, c), (dr, dc), (warehouse.len(), warehouse[0].len()))
            else {
                panic!("box shouldn't be at the edge!");
            };
            move_warehouse(warehouse, (nr, nc), (dr, dc))?;
            assert!(warehouse[nr][nc] == '.');
            warehouse[nr][nc] = thing_here;
            warehouse[r][c] = '.';
            Ok(())
        }
        _ => panic!("unknown item"),
    }
}

pub fn solve_str(trimmed_instr: &str) -> Result<(usize, usize), Box<dyn Error>> {
    // p1:
    // move the robot @ using the move arrows
    // sum the "coordinates" of each box:
    // 100 * r + c
    // r and c both 0-indexed
    // input: [ a rectangle map of # . O @ ]\n\n[ arrows < ^ v >]\n[ more arrows ]\n...
    let &[mapstr, arrowstr] = trimmed_instr.split("\n\n").collect::<Vec<_>>().as_slice() else {
        panic!("invalid data!");
    };
    let (mut warehouse, mut bot) = get_warehouse_and_robot(mapstr);
    let mut wide = WideWarehouse::from((&warehouse, &bot));
    for dir in arrowstr.chars() {
        let _ = bot.try_move(&mut warehouse, dir);
        let _ = wide.try_move_bot(dir);
    }
    let p1 = sum_coords(&warehouse);
    let p2 = sum_coords(&wide.map);
    Ok((p1, p2))
}

fn sum_coords(warehouse: &Vec<Vec<char>>) -> usize {
    warehouse
        .iter()
        .enumerate()
        .map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter_map(|(c, &thing)| {
                    if thing == 'O' || thing == '[' {
                        Some(c + 100 * r)
                    } else {
                        None
                    }
                })
                .sum::<usize>()
        })
        .sum()
}

fn get_warehouse_and_robot(warehouse_str: &str) -> (Vec<Vec<char>>, Robot) {
    let mut warehouse = str_to_vec_vec(warehouse_str, |c| c);
    let r = warehouse.iter().position(|row| row.contains(&'@')).unwrap();
    let c = warehouse[r].iter().position(|&cell| cell == '@').unwrap();
    let bot = Robot { r, c };
    warehouse[r][c] = '.';
    (warehouse, bot)
}

struct WideWarehouse {
    // @ should also be in the map
    map: Vec<Vec<char>>,
    robot: WideBot,
}

struct WideBot {
    r: usize,
    c: usize,
}

impl WideWarehouse {
    fn try_move_bot(&mut self, dir: char) -> Result<(), String> {
        let (dr, dc) = dir_to_dr_dc(dir)?;
        self.move_things((dr, dc), self.robot.r, vec![self.robot.c])?;
        Ok(())
    }

    // dr, dc should be among -1,0  1,0  0,-1  0,1
    // if dr is 0, we are moving sideways, then we should have only 1 row and 1 col
    // if dc is 0, we are moving up/down, then we should have only 1 row and possibly multiple cols
    // input row and cols must be within bounds
    fn move_things(
        &mut self,
        (dr, dc): (i32, i32),
        row: usize,
        cols: Vec<usize>,
    ) -> Result<(), String> {
        if dr == 0 {
            // move sideways logic
            // move within one row
            let col = cols[0];
            let thing_here = self.map[row][col];
            match thing_here {
                '#' => Err("can't move wall".to_owned()),
                '.' => Ok(()),
                '@' | '[' | ']' => {
                    // move the next thing
                    // must be in bound cuz wall
                    let (_, nc) =
                        in_bounds((row, col), (0, dc), (self.map.len(), self.map[0].len()))
                            .unwrap();
                    self.move_things((0, dc), row, vec![nc])?;
                    // success!
                    self.map[row][nc] = thing_here;
                    self.map[row][col] = '.';
                    if thing_here == '@' {
                        self.robot.c = nc;
                    }
                    Ok(())
                }
                _ => panic!("unknown thing here"),
            }
        } else {
            // dc = 0
            // move up/down logic
            // possibly move many cols
            let mut moving_bot = false;
            if cols.len() == 0 {
                return Ok(());
            }
            let mut next_cols = vec![];
            for &col in cols.iter() {
                let thing_here = self.map[row][col];
                match thing_here {
                    '#' => return Err("can't move wall".to_owned()),
                    '.' => (), // ok to move
                    '@' | '[' | ']' => {
                        if thing_here == '@' {
                            moving_bot = true;
                        }
                        next_cols.push(col);
                        let nr = (row as i32 + dr) as usize;
                        if self.map[nr][col] == '[' {
                            next_cols.push(col + 1);
                        } else if self.map[nr][col] == ']' {
                            next_cols.push(col - 1);
                        }

                    },
                    _ => panic!("unknown thing here"),
                }
            }
            next_cols.dedup();
            let nr = (row as i32 + dr) as usize;
            self.move_things((dr, 0), nr, next_cols)?;
            // success!
            for col in cols {
                if self.map[row][col] == '.' {
                    continue;
                }
                if self.map[nr][col] != '.' {
                    panic!("not empty! r{nr}c{col}");
                }
                self.map[nr][col] = self.map[row][col];
                self.map[row][col] = '.';
            }
            if moving_bot {
                self.robot.r = nr;
            }
            Ok(())
        }
    }
}

impl Display for WideWarehouse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in self.map.iter() {
            writeln!(f, "{}", row.iter().collect::<String>())?;
        }
        Ok(())
    }
}

impl From<(&Vec<Vec<char>>, &Robot)> for WideWarehouse {
    fn from((narrow_map, narrow_robot): (&Vec<Vec<char>>, &Robot)) -> Self {
        let mut map: Vec<Vec<_>> = narrow_map
            .iter()
            .map(|row| {
                row.iter()
                    .map(|narrow_thing| match narrow_thing {
                        '.' => ['.', '.'],
                        '#' => ['#', '#'],
                        'O' => ['[', ']'],
                        _ => panic!("unknown narrow thing"),
                    })
                    .flatten()
                    .collect()
            })
            .collect();
        map[narrow_robot.r][narrow_robot.c * 2] = '@';
        Self {
            map,
            robot: WideBot {
                r: narrow_robot.r,
                c: narrow_robot.c * 2,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small() -> Result<(), Box<dyn Error>> {
        let (p1, _) = solve_str(
            "\
########
#..O.O.#
##@.O..#
#...O..#
#.#.O..#
#...O..#
#......#
########

<^^>>>vv<v>>v<<",
        )?;
        assert_eq!(p1, 2028);
        Ok(())
    }

    #[test]
    fn test_p2() {
        let _ = solve_str("\
#######
#...#.#
#.....#
#..OO@#
#..O..#
#.....#
#######

<vv<<^^<<^^");
    }

    #[test]
    fn test_big() -> Result<(), Box<dyn Error>> {
        let (p1, p2) = solve_str(
            "\
##########
#..O..O.O#
#......O.#
#.OO..O.O#
#..O@..O.#
#O#..O...#
#O..O..O.#
#.OO.O.OO#
#....O...#
##########

<vv>^<v^>v>^vv^v>v<>v^v<v<^vv<<<^><<><>>v<vvv<>^v^>^<<<><<v<<<v^vv^v>^
vvv<<^>^v^^><<>>><>^<<><^vv^^<>vvv<>><^^v>^>vv<>v<<<<v<^v>^<^^>>>^<v<v
><>vv>v^v^<>><>>>><^^>vv>v<^^^>>v^v^<^^>v^^>v^<^v>v<>>v^v^<v>v^^<^^vv<
<<v<^>>^^^^>>>v^<>vvv^><v<<<>^^^vv^<vvv>^>v<^^^^v<>^>vvvv><>>v^<<^^^^^
^><^><>>><>^^<<^^v>>><^<v>^<vv>>v>>>^v><>^v><<<<v>>v<v<v>vvv>^<><<>^><
^>><>^v<><^vvv<^^<><v<<<<<><^v<<<><<<^^<v<^^^><^>>^<v^><<<^>>^v<v^v<v^
>^>>^v>vv>^<<^v<>><<><<v<<v><>v<^vv<<<>^^v^>^^>>><<^v>>v^v><^^>>^<>vv^
<><^^>^^^<><vvvvv^v<v<<>^v<v>v<<^><<><<><<<^^<<<^<<>><<><^^^>^^<>^>v<>
^^>vv<^v^v<vv>^<><v<^v>^^^>>>^^vvv^>vvv<>>>^<^>>>>>^<<^v>^vvv<>^<><<v>
v^^>>><<^^<>>^v^<v^vv<>v^<<>^<^v^v><^<<<><<^<v><v<>vv>>v><v^<vv<>v^<<^",
        )?;
        assert_eq!((p1, p2), (10092, 9021));
        Ok(())
    }
}
