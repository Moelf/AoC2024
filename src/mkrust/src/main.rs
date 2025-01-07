mod shared;
mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;
mod day11;
mod day12;
mod day13;
mod day14;
mod day15;
mod day16;
mod day17;

/// To run:
/// $ [executable-name] dayXX path/to/input.txt
/// e.g.
/// $ cargo run -- day01 ../../input/day01_mk.txt

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let task = &args[1];
    let input_filepath = &args[2];
    match task.as_str() {
        "day01" => day01::solve(input_filepath),
        "day02" => day02::solve(input_filepath),
        "day03" => day03::solve(input_filepath),
        "day04" => day04::solve(input_filepath),
        "day05" => day05::solve(input_filepath),
        "day06" => day06::solve(input_filepath),
        "day07" => day07::solve(input_filepath),
        "day08" => day08::solve(input_filepath),
        "day09" => day09::solve(input_filepath),
        "day10" => day10::solve(input_filepath),
        "day11" => day11::solve(input_filepath),
        "day12" => shared::solve(input_filepath, day12::solve_str),
        "day13" => shared::solve(input_filepath, day13::solve_str),
        "day14" => shared::solve(input_filepath, |instr| day14::solve_str(instr, (101, 103), true)),
        "day15" => shared::solve(input_filepath, day15::solve_str),
        "day16" => shared::solve(input_filepath, day16::solve_str),
        "day17" => day17::solve(input_filepath),
        _ => panic!("mk didn't do homework for {}", task),
    }
}
