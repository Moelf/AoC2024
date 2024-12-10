use std::io::BufRead;

pub fn solve(input_filepath: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut count_safe: usize = 0;
    let mut count_dampen: usize = 0;
    std::io::BufReader::new(std::fs::File::open(input_filepath)?)
        .lines()
        .flatten()
        .for_each(|line| {
            let nums = line
                .split_whitespace()
                .map(|numstr| {
                    numstr
                        .parse::<i32>()
                        .expect(&format!("cannot parse to i32: {}", numstr))
                })
                .collect();
            if is_report_safe(&nums) {
                count_safe += 1;
            }
            if is_report_safe_with_dampen(&nums) {
                count_dampen += 1;
            }
        });
    println!("{}", count_safe);
    println!("{}", count_dampen);
    Ok(())
}

fn is_report_safe_with_dampen(nums: &Vec<i32>) -> bool {
    (0..nums.len()).any(|i| {
        let mut dampen = nums.clone();
        dampen.remove(i);
        is_report_safe(&dampen)
    })
}

fn is_report_safe(nums: &Vec<i32>) -> bool {
    if nums.len() == 0 {
        return false;
    }
    if nums.len() == 1 {
        return true;
    }
    if nums[1] == nums[0] {
        return false;
    }
    if (nums[1] - nums[0]).abs() > 3 {
        return false;
    }
    let is_inc = nums[1] > nums[0];
    let mut prev = &nums[1];
    for x in nums[2..].iter() {
        if x == prev {
            return false;
        }
        if (x > prev) ^ is_inc {
            return false;
        }
        if (x - prev).abs() > 3 {
            return false;
        }
        prev = x;
    }
    return true;
}
