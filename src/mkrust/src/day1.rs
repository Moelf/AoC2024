use std::{collections::HashMap, io::BufRead};

pub fn solve(input_filepath: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut nums1: Vec<i32> = vec![];
    let mut nums2: Vec<i32> = vec![];
    for line in std::io::BufReader::new(std::fs::File::open(input_filepath)?)
        .lines()
        .flatten()
    {
        let line_nums = line
            .split_whitespace()
            .map(|numstr| {
                numstr
                    .parse::<i32>()
                    .expect(&format!("cannot parse to number: {}", numstr))
            })
            .collect::<Vec<_>>();
        nums1.push(line_nums[0]);
        nums2.push(line_nums[1]);
    }
    nums1.sort();
    nums2.sort();

    solve_part1(&nums1, &nums2);
    solve_part2(&nums1, &nums2);

    Ok(())
}

fn solve_part1(nums1: &Vec<i32>, nums2: &Vec<i32>) {
    let result = std::iter::zip(nums1, nums2)
        .map(|(x, y)| (x - y).abs())
        .sum::<i32>();
    println!("part 1: {}", result);
}

fn solve_part2(nums1: &Vec<i32>, nums2: &Vec<i32>) {
    let counts1 = get_counts(nums1);
    let counts2 = get_counts(nums2);
    let result: usize = counts1
        .iter()
        .map(|(num_in_1, count_in_1)| (*num_in_1 as usize) * count_in_1 * counts2.get(num_in_1).unwrap_or_else(|| &0))
        .sum();
    println!("part 2: {}", result);
}

fn get_counts(nums: &Vec<i32>) -> HashMap<i32, usize> {
    let mut result: HashMap<i32, usize> = HashMap::new();
    nums.iter().for_each(|x| *result.entry(*x).or_default() += 1);
    result
}
