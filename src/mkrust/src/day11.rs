use std::{collections::HashMap, error::Error};

pub fn solve(input_filepath: &str) -> Result<(), Box<dyn Error>> {
    let (p1, p2) = solve_str(&std::fs::read_to_string(input_filepath)?)?;
    println!("{}\n{}", p1, p2);
    Ok(())
}

fn solve_str(instr: &str) -> Result<(usize, usize), Box<dyn Error>> {
    let nums: Vec<u64> = instr
        .trim()
        .split(' ')
        .map(|ss| ss.parse().unwrap())
        .collect();
    let mut nums_count = HashMap::new();
    for n in nums {
        *nums_count.entry(n).or_insert(0) += 1;
    }
    let mut p1 = 0;
    let mut p2 = 0;
    for i in 1..=75 {
        nums_count = blink_fast(nums_count)?;
        if i == 25 {
            p1 = nums_count.values().sum();
        }
        if i == 75 {
            p2 = nums_count.values().sum();
        }
    }
    Ok((p1, p2))
}

fn blink_fast(nums: HashMap<u64, usize>) -> Result<HashMap<u64, usize>, Box<dyn Error>> {
    let mut result = HashMap::new();
    for (num, count) in nums {
        if num == 0 {
            *result.entry(1).or_insert(0) += count;
            continue;
        }
        let ns = num.to_string();
        if ns.len() % 2 == 0 {
            let left: u64 = ns[..ns.len() / 2].parse()?;
            let right: u64 = ns[ns.len() / 2..].parse()?;
            *result.entry(left).or_insert(0) += count;
            *result.entry(right).or_insert(0) += count;
            continue;
        } else {
            *result.entry(num * 2024).or_insert(0) += count;
        }
    }
    Ok(result)
}
