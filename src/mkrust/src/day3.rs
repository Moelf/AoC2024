pub fn solve(input_filepath: &str) -> Result<(), Box<dyn std::error::Error>> {
    let memory = std::fs::read_to_string(input_filepath)?;
    let re = regex::Regex::new(r"mul\((?<first>\d+),(?<second>\d+)\)")?;

    println!("{}", part1(&re, &memory));
    println!("{}", part2(&re, &memory));

    Ok(())
}

fn part1(re: &regex::Regex, memory: &str) -> u32 {
    re.captures_iter(&memory)
        .map(|cap| {
            let num1 = cap["first"]
                .parse::<u32>()
                .expect(&format!("cannot parse to number: {}", &cap["first"]));
            let num2 = cap["second"]
                .parse::<u32>()
                .expect(&format!("cannot parse to number: {}", &cap["second"]));
            num1 * num2
        })
        .sum::<u32>()
}

fn find_from(re: &regex::Regex, haystack: &str, start: usize) -> Option<usize> {
    re.find_at(haystack, start).map(|hit| hit.start())
}

fn part2(re: &regex::Regex, memory: &str) -> u32 {
    let mut is_enabled = true;
    let mut start_i: usize = 0;
    let mut result: u32 = 0;
    while start_i < memory.len() {
        if is_enabled {
            match find_from(
                &regex::Regex::new(r"don\'t\(\)").expect("can't parse regex"),
                memory,
                start_i,
            ) {
                Some(j) => {
                    result += part1(&re, &memory[start_i..j]);
                    is_enabled = false;
                    start_i = j + "don't()".len();
                }
                None => {
                    return result + part1(&re, &memory[start_i..]);
                }
            }
        } else {
            match find_from(
                &regex::Regex::new(r"do\(\)").expect("can't parse regex"),
                memory,
                start_i,
            ) {
                Some(j) => {
                    is_enabled = true;
                    start_i = j + "do()".len();
                }
                None => {
                    return result;
                }
            }
        }
    }
    return result;
}
