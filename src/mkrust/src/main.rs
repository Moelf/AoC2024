mod day1;
mod day2;
mod day3;
mod day4;

/// To run:
/// $ [executable-name] dayXX path/to/input.txt
/// e.g.
/// $ cargo run -- day01 ../../input/day01_mk.txt

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let task = &args[1];
    let input_filepath = &args[2];
    match task.as_str() {
        "day01" => day1::solve(input_filepath),
        "day02" => day2::solve(input_filepath),
        "day03" => day3::solve(input_filepath),
        "day04" => day4::solve(input_filepath),
        _ => {
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("invalid task: {}", task),
            )))
        }
    }
}
