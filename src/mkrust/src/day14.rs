use std::error::Error;

use regex::Regex;

struct Robot {
    px: i32,
    py: i32,
    vx: i32,
    vy: i32,
}

impl Robot {
    fn move_it(&mut self, secs: i32, (width, height): (i32, i32)) {
        self.px = (self.px + self.vx * secs).rem_euclid(width);
        self.py = (self.py + self.vy * secs).rem_euclid(height);
    }
}

fn is_tree(bots: &Vec<Robot>, (width, height): (i32, i32)) -> bool {
    let mut map = vec![vec![" "; width as usize]; height as usize];
    for bot in bots {
        map[bot.py as usize][bot.px as usize] = "*";
    }
    let answer = map
        .iter()
        .map(|row| row.concat())
        .any(|row| row.contains("**********"));
    /*
        if answer {
            for row in map {
                println!("{}", row.concat());
            }
        }
                                                                                 *
                         *                                                   *

                                     *
                           *  *                     *
                                                                                             *
                                             *

                    *              *                                                           *

                                 *               *                                  *
                                                *                         *             *     *
                                                             *                *
                                                                      *
               *
                                         *
                  *
                                    *          *                               *
     *                                                                                                 *
                               *   *           *
       *                                                                               *
                                *      *                                  *
      *                                                                                           *
                                                        *
                                           * *

    *                           *                                                     *
         *                                              *
                                                                     **

                                                    *
                          *                                         *
               *                                                    *
          *                                                        *
                    *
                                                                                    *
            *                  *                            *
                                                                                                       *
    *         *
       *
                                                        *       *                        *
            *
                                                                               *                    *
                                    *
                                                                       *
                                                *
                                                                     *

                                              *   *              *                  *
    *
                                                                                                *
                                        *

    *                                  *               *******************************
                                                       *                             *
                                                       *                             *
                                                       *                             *
                                         * *           *                             *
                                                       *              *              *   *
    *                                                  *             ***             *
                        *                              *            *****            *
                                                       *           *******           * *    *
                        *                     *        *          *********          *          *
                                *                      *            *****            *
                                                       *           *******           *        *
                                                       *          *********          *     * *
                                                       *         ***********         *             *
                  *                                    *        *************        *                 *
            *      *                                   *          *********          *
              *                        *        *      *         ***********         *
                                                       *        *************        *                  *
                      **                         *     *       ***************       *      *
                *      *   *                        *  *      *****************      *      *
                                                       *        *************        *
                                                       *       ***************       *
                                                       *      *****************      * *
                                                     * *     *******************     *
                                       **     *        *    *********************    *
                                                       *             ***             *
       *       *                                       *             ***             *
                                                       *             ***             *
                                                       *                             *
                                                       *                             *
                                                       *                             *
                                                     * *                             *
                                               *       *******************************              *
                                                                                         *
                              *

                       *                                                     *    *
                                 *
                       *


                                              *
                                                              *
                            *
                                                                    *                **
                                                                   *

                                                                                                        *
                                         *       *                                                    *
                                                        *                 *
    */
    answer
}

fn quadrant((x, y): (i32, i32), (width, height): (i32, i32)) -> u8 {
    if x * 2 == width - 1 || y * 2 == height - 1 {
        return 0;
    }
    match (x * 2 < width - 1, y * 2 < height - 1) {
        (true, true) => 1,
        (true, false) => 2,
        (false, true) => 3,
        (false, false) => 4,
    }
}

pub fn solve_str(
    instr: &str,
    (width, height): (i32, i32),
    run_part2: bool,
) -> Result<(usize, usize), Box<dyn Error>> {
    let re = Regex::new(r"^p=(?<px>\d+),(?<py>\d+) v=(?<vx>-?\d+),(?<vy>-?\d+)$")?;
    let mut counts = [0; 4];
    let mut bots: Vec<_> = instr
        .split('\n')
        .map(|line| {
            let cap = re.captures(line).unwrap();
            let (px, py, vx, vy): (i32, i32, i32, i32) = (
                cap["px"].parse().unwrap(),
                cap["py"].parse().unwrap(),
                cap["vx"].parse().unwrap(),
                cap["vy"].parse().unwrap(),
            );
            Robot { px, py, vx, vy }
        })
        .collect();
    let mut p2 = 0;
    let mut keep_looping = true;
    while keep_looping {
        p2 += 1;
        bots.iter_mut().for_each(|bot| {
            bot.move_it(1, (width, height));
            if p2 == 100 {
                let q = quadrant((bot.px, bot.py), (width, height));
                if q == 0 {
                    return;
                }
                counts[usize::from(q) - 1] += 1;
                if !run_part2 {
                    keep_looping = false;
                }
            }
        });
        if is_tree(&bots, (width, height)) {
            break;
        }
    }
    let p1 = counts.iter().fold(1, |acc, elem| acc * elem);
    Ok((p1, p2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() -> Result<(), Box<dyn Error>> {
        let (p1, _) = solve_str(
            "\
p=0,4 v=3,-3
p=6,3 v=-1,-3
p=10,3 v=-1,2
p=2,0 v=2,-1
p=0,0 v=1,3
p=3,0 v=-2,-2
p=7,6 v=-1,-3
p=3,0 v=-1,-2
p=9,3 v=2,3
p=7,3 v=-1,2
p=2,4 v=2,-3
p=9,5 v=-3,-3",
            (11, 7),
            false,
        )?;
        assert_eq!(p1, 12);
        Ok(())
    }
}
