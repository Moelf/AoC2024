mod day1;

/// To run:
/// $ [executable-name] day1 path/to/input.txt
/// e.g.
/// $ cargo run -- day1 ../../input/day01_mk.txt

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let task = &args[1];
    let input_filepath = &args[2];
    match task.as_str() {
        "day01" => {
            day1::solve(input_filepath)?;
            Ok(())
        }
        _ => {
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("invalid task: {}", task),
            )))
        }
    }
}
