pub fn solve(input_filepath: &str) -> Result<(), Box<dyn std::error::Error>> {
    let inputstr = std::fs::read_to_string(input_filepath)?;
    let (p1, p2) = solve_str(&inputstr)?;
    println!("{}\n{}", p1, p2);
    Ok(())
}

fn solve_str(inputstr: &str) -> Result<(u64, u64), Box<dyn std::error::Error>> {
    let input: Vec<_> = inputstr
        .split('\n')
        .filter_map(|line| {
            if line == "" {
                return None;
            }
            let mut line = line.split(": ");
            let testval: u64 = line.next().unwrap().parse().unwrap();
            let nums: Vec<u64> = line
                .next()
                .unwrap()
                .split(' ')
                .map(|s| s.parse().unwrap())
                .collect();
            Some((testval, nums))
        })
        .collect();
    let part1result: u64 = input
        .iter()
        .filter(|(testval, nums)| can_equate(*testval, &nums))
        .map(|(testval, _)| testval)
        .sum();
    let part2result: u64 = input
        .iter()
        .filter(|(testval, nums)| can_equate2(*testval, &nums, None))
        .map(|(testval, _)| testval)
        .sum();
    Ok((part1result, part2result))
}

// assuming there are always >= one num
fn can_equate(testval: u64, nums: &[u64]) -> bool {
    assert!(nums.len() >= 1);
    if nums.len() == 1 {
        return testval == nums[0];
    }
    // back to front
    let lastnum = nums.last().unwrap();
    if testval % lastnum == 0 {
        // can try div
        if can_equate(testval / lastnum, &nums[..(nums.len() - 1)]) {
            return true;
        }
    }
    if testval > *lastnum {
        if can_equate(testval - lastnum, &nums[..(nums.len() - 1)]) {
            return true;
        }
    }
    false
}

fn can_equate2(target: u64, nums: &[u64], current: Option<u64>) -> bool {
    // go from front
    // can + * or concat
    let Some(current) = current else {
        return can_equate2(target, &nums[1..], Some(nums[0]));
    };
    if nums.len() == 0 {
        return current == target;
    }
    let first = nums[0];
    if can_equate2(target, &nums[1..], Some(current * first)) {
        return true;
    }
    if can_equate2(target, &nums[1..], Some(current + first)) {
        return true;
    }
    if can_equate2(target, &nums[1..], Some(concat(current, first))) {
        return true;
    }
    return false;
}

fn concat(x: u64, y: u64) -> u64 {
    let digits = y.to_string().len();
    x * 10u64.pow(digits as u32) + y
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn concat_test() {
        assert_eq!(concat(15, 6), 156);
    }

    #[test]
    fn part2test() {
        let instr = "\
190: 10 19
3267: 81 40 27
83: 17 5
156: 15 6
7290: 6 8 6 15
161011: 16 10 13
192: 17 8 14
21037: 9 7 18 13
292: 11 6 16 20";
        let result = solve_str(instr);
        println!("{:?}", result);
        assert_eq!(result.unwrap(), (3749, 11387));
    }
}
