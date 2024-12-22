use std::error::Error;

use regex::Regex;

struct Machine {
    // 3 tokens
    ax: u64,
    ay: u64,
    // 1 token
    bx: u64,
    by: u64,
    px: u64,
    py: u64,
}

impl Machine {
    fn cheapest_core(
        (ax, ay): (u64, u64),
        (bx, by): (u64, u64),
        (px, py): (u64, u64),
    ) -> Option<usize> {
        if let (Ok(apresses), Ok(bpresses)) = (
            div(
                i128::from(px * by) - i128::from(py * bx),
                i128::from(ax * by) - i128::from(ay * bx),
            ),
            div(
                i128::from(px * ay) - i128::from(py * ax),
                i128::from(ay * bx) - i128::from(ax * by),
            ),
        ) {
            return Some((3 * apresses + bpresses) as usize);
        }
        // many reasons to fail:
        // * one is a multiple of the other
        // ** one is 0,0
        // * impossible
        if are_linear((ax, ay), (bx, by)) {
            todo!()
        }
        None
    }

    fn cheapest(&self) -> Option<usize> {
        Self::cheapest_core((self.ax, self.ay), (self.bx, self.by), (self.px, self.py))
    }

    fn cheapest_p2(&self) -> Option<usize> {
        let (real_px, real_py) = (10000000000000 + self.px, 10000000000000 + self.py);
        Self::cheapest_core((self.ax, self.ay), (self.bx, self.by), (real_px, real_py))
    }
}

fn div(x: i128, y: i128) -> Result<i128, ()> {
    if y == 0 {
        Err(())
    } else if x % y != 0 {
        Err(())
    } else {
        Ok(x / y)
    }
}

fn are_linear((ax, ay): (u64, u64), (bx, by): (u64, u64)) -> bool {
    ax * by == ay * bx
}

pub fn solve_str(instr: &str) -> Result<(usize, usize), Box<dyn Error>> {
    let machines: Vec<_> = instr
        .split("\n\n")
        .map(|machinestr| {
            let &[aline, bline, prize_line] = machinestr.split('\n').collect::<Vec<_>>().as_slice()
            else {
                panic!("can't parse machine {machinestr}");
            };
            let acaps = Regex::new(r"Button A: X\+(?<ax>\d+), Y\+(?<ay>\d+)")
                .unwrap()
                .captures(aline)
                .unwrap();
            let (ax, ay) = (acaps["ax"].parse().unwrap(), acaps["ay"].parse().unwrap());
            let bcaps = Regex::new(r"Button B: X\+(?<bx>\d+), Y\+(?<by>\d+)")
                .unwrap()
                .captures(bline)
                .unwrap();
            let (bx, by) = (bcaps["bx"].parse().unwrap(), bcaps["by"].parse().unwrap());
            let prize_caps = Regex::new(r"Prize: X=(?<px>\d+), Y=(?<py>\d+)")
                .unwrap()
                .captures(prize_line)
                .unwrap();
            let (px, py) = (
                prize_caps["px"].parse().unwrap(),
                prize_caps["py"].parse().unwrap(),
            );
            Machine {
                ax,
                ay,
                bx,
                by,
                px,
                py,
            }
        })
        .collect();
    let p1: usize = machines.iter().map(|m| m.cheapest().unwrap_or(0)).sum();
    let p2: usize = machines.iter().map(|m| m.cheapest_p2().unwrap_or(0)).sum();
    Ok((p1, p2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_linear() {
        assert!(are_linear((0, 0), (1, 3)));
        assert!(are_linear((2, 6), (1, 3)));
        assert!(are_linear((2, 6), (3, 9)));
        assert!(are_linear((0, 0), (5, 0)));
        assert!(are_linear((6, 0), (5, 0)));
        assert!(!are_linear((0, 1), (5, 0)));
        assert!(!are_linear((3, 1), (5, 6)));
    }

    #[test]
    fn test1() -> Result<(), Box<dyn Error>> {
        let (p1, _) = solve_str(
            "\
Button A: X+94, Y+34
Button B: X+22, Y+67
Prize: X=8400, Y=5400

Button A: X+26, Y+66
Button B: X+67, Y+21
Prize: X=12748, Y=12176

Button A: X+17, Y+86
Button B: X+84, Y+37
Prize: X=7870, Y=6450

Button A: X+69, Y+23
Button B: X+27, Y+71
Prize: X=18641, Y=10279",
        )?;
        assert_eq!(p1, 480);
        Ok(())
    }
}
