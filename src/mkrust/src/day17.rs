use std::error::Error;

pub fn solve(input_filepath: &str) -> Result<(), Box<dyn Error>> {
    let input = std::fs::read_to_string(input_filepath)?;
    let (p1, p2) = solve_str(&input.trim())?;
    println!("{p1}\n{p2}");
    Ok(())
}

fn solve_str(input: &str) -> Result<(String, u32), Box<dyn Error>> {
    let &[aline, bline, cline, _, progline] = input.split('\n').collect::<Vec<_>>().as_slice()
    else {
        panic!("bad input! {}", input)
    };
    let a: u32 = aline["Register A: ".len()..].parse()?;
    let b: u32 = bline["Register B: ".len()..].parse()?;
    let c: u32 = cline["Register C: ".len()..].parse()?;
    let prog: Vec<u8> = progline["Program: ".len()..]
        .split(',')
        .map(|x| x.parse().unwrap())
        .collect();
    let output = run_programme(a, b, c, &prog, false);
    let p1 = output
        .iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join(",");
    Ok((p1, 0))
}

fn solve_p2(programme: &Vec<u8>)

fn run_programme(mut a: u32, mut b: u32, mut c: u32, prog: &Vec<u8>, stop_early: bool) -> Vec<u8> {
    let mut prog_ptr = 0;
    let mut output = vec![];
    while prog_ptr < prog.len() - 1 {
        let opcode = prog[prog_ptr];
        let operand = prog[prog_ptr + 1];
        let mut advance_ptr = true;
        match opcode {
            0 => a /= 2u32.pow(get_combo_operand(operand, a, b, c)),
            1 => b ^= u32::from(operand),
            2 => b = get_combo_operand(operand, a, b, c) % 8,
            3 => {
                if a != 0 {
                    prog_ptr = operand.into();
                    advance_ptr = false;
                }
            }
            4 => b ^= c,
            5 => {
                output.push((get_combo_operand(operand, a, b, c) % 8) as u8);
                if stop_early && output.len() > prog.len() {
                    break;
                }
            }
            6 => b = a / 2u32.pow(get_combo_operand(operand, a, b, c)),
            7 => c = a / 2u32.pow(get_combo_operand(operand, a, b, c)),
            _ => panic!("invalid opcode"),
        }
        if advance_ptr {
            prog_ptr += 2;
        }
    }
    output
}

fn get_combo_operand(operand: u8, a: u32, b: u32, c: u32) -> u32 {
    match operand {
        0 | 1 | 2 | 3 => operand.into(),
        4 => a,
        5 => b,
        6 => c,
        _ => panic!("invalid combo operand"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        let (p1, _) = solve_str(
            "\
Register A: 729
Register B: 0
Register C: 0

Program: 0,1,5,4,3,0",
        )
        .unwrap();
        assert_eq!(p1, "4,6,3,5,6,3,5,2,1,0");
    }

    #[test]
    fn test2() {
        let (_, p2) = solve_str(
            "\
Register A: 2024
Register B: 0
Register C: 0

Program: 0,3,5,4,3,0",
        )
        .unwrap();
        assert_eq!(p2, 117440);
    }
}
