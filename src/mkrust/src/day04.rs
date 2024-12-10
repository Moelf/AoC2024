enum Dir {
    N,
    NE,
    E,
    SE,
    S,
    SW,
    W,
    NW,
}

pub fn solve(input_filepath: &str) -> Result<(), Box<dyn std::error::Error>> {
    let chars: Vec<Vec<char>> = std::fs::read_to_string(input_filepath)?
        .split("\n")
        .map(|s| s.chars().collect())
        .collect();
    println!("{}", part1(&chars));
    println!("{}", part2(&chars));
    Ok(())
}

fn part1(chars: &Vec<Vec<char>>) -> usize {
    let mut count = 0;
    (0..chars.len()).for_each(|r| {
        (0..chars[r].len()).for_each(|c| {
            use Dir::*;
            [N, NE, E, SE, S, SW, W, NW].iter().for_each(|d| {
                if is_word(&chars, (r as i32, c as i32), d, "XMAS") {
                    count += 1;
                }
            });
        });
    });
    count
}

fn is_word(chars: &Vec<Vec<char>>, (r, c): (i32, i32), dir: &Dir, word: &str) -> bool {
    use Dir::*;
    if word.len() == 0 {
        return true;
    }
    if r < 0 || (r as usize) >= chars.len() || c < 0 || (c as usize) >= chars[r as usize].len() {
        return false;
    }
    if chars[r as usize][c as usize]
        != word
            .chars()
            .nth(0)
            .expect(&format!("word should have a char: {}", word))
    {
        return false;
    }
    let (nr, nc) = match dir {
        N => (r - 1, c),
        NE => (r - 1, c + 1),
        E => (r, c + 1),
        SE => (r + 1, c + 1),
        S => (r + 1, c),
        SW => (r + 1, c - 1),
        W => (r, c - 1),
        NW => (r - 1, c - 1),
    };
    return is_word(chars, (nr, nc), dir, &word[1..]);
}

fn part2(chars: &Vec<Vec<char>>) -> usize {
    let mut count = 0;
    (1..=chars.len() - 2).for_each(|r| {
        (1..=chars[r].len() - 2).for_each(|c| {
            if is_x_mas(chars, (r, c)) {
                count += 1;
            }
        });
    });
    count
}

fn is_x_mas(chars: &Vec<Vec<char>>, (cr, cc): (usize, usize)) -> bool {
    let cr = cr as i32;
    let cc = cc as i32;
    (is_word(chars, (cr - 1, cc - 1), &Dir::SE, "MAS")
        || is_word(chars, (cr - 1, cc - 1), &Dir::SE, "SAM"))
        && (is_word(chars, (cr + 1, cc - 1), &Dir::NE, "MAS")
            || is_word(chars, (cr + 1, cc - 1), &Dir::NE, "SAM"))
}
