use std::collections::VecDeque;

pub fn solve(input_filepath: &str) -> Result<(), Box<dyn std::error::Error>> {
    let (p1, p2) = solve_str(&std::fs::read_to_string(input_filepath)?.trim())?;
    println!("{p1}\n{p2}");
    Ok(())
}

fn solve_str(instr: &str) -> Result<(usize, usize), Box<dyn std::error::Error>> {
    // input compressed str
    let mut in_nums: VecDeque<_> = instr
        .chars()
        .enumerate()
        .map(|(i, c)| {
            let size = c.to_digit(10).unwrap() as usize;
            let id_mult: Option<usize> = if i % 2 == 1 { None } else { Some(i / 2) };
            (id_mult, size)
        })
        .collect();
    Ok((part1(&in_nums), part2(&mut in_nums)))
}

fn part2(in_nums: &mut VecDeque<(Option<usize>, usize)>) -> usize {
    let mut try_move_nums_elem_id = (in_nums.len() - 1) as i64;
    // possible bug / optimisation: track start_try_gap_idx
    while try_move_nums_elem_id >= 0 {
        let try_move_elem_id = try_move_nums_elem_id as usize;
        let (Some(id_mult), file_size) = in_nums[try_move_elem_id] else {
            // not a file
            try_move_nums_elem_id -= 1;
            continue;
        };
        // try to find a gap for it
        let Some(gap_position) = in_nums.iter().position(|&(idopt, gapsize)| {
            if let Some(_) = idopt {
                return false;
            }
            gapsize >= file_size
        }) else {
            // no gap can fit
            try_move_nums_elem_id -= 1;
            continue;
        };
        if gap_position >= try_move_elem_id {
            // gap is behind
            try_move_nums_elem_id -= 1;
            continue;
        }
        // move here
        in_nums[gap_position].1 -= file_size;
        in_nums[try_move_elem_id].0 = None;
        in_nums.insert(gap_position, (Some(id_mult), file_size));
        // try_move_nums_elem_id -= 1 is not necessary because we inserted
    }
    let mut mem_idx = 0usize;
    let mut result = 0usize;
    in_nums.iter().for_each(|&(idmult_opt, size)| {
        if let Some(idmult) = idmult_opt {
            result += idmult * (mem_idx + mem_idx + size - 1) * size / 2;
        }
        mem_idx += size;
    });
    result
}

fn part1(in_nums: &VecDeque<(Option<usize>, usize)>) -> usize {
    // expanded str index
    let mut mem_idx = 0usize;
    // output
    let mut part1result = 0usize;
    let mut in_nums = in_nums.clone();
    while let Some(front) = in_nums.pop_front() {
        match front {
            (Some(id_mult), size) => {
                part1result += id_mult * (mem_idx + mem_idx + size - 1) * size / 2;
                mem_idx += size;
            }
            (None, mut gap_size) => {
                while gap_size > 0 {
                    // take from back
                    let Some((id_mult, back_file_size)) = pop_some_from_back(&mut in_nums) else {
                        break;
                    };
                    match gap_size > back_file_size {
                        true => {
                            part1result +=
                                id_mult * (mem_idx + mem_idx + back_file_size - 1) * back_file_size
                                    / 2;
                            mem_idx += back_file_size;
                            gap_size -= back_file_size;
                        }
                        false => {
                            part1result +=
                                id_mult * (mem_idx + mem_idx + gap_size - 1) * gap_size / 2;
                            mem_idx += gap_size;
                            let leftover_back_size = back_file_size - gap_size;
                            // put leftover back
                            in_nums.push_back((Some(id_mult), leftover_back_size));
                            break;
                        }
                    }
                }
            }
        }
    }
    part1result
}

fn pop_some_from_back<T, U>(v: &mut VecDeque<(Option<T>, U)>) -> Option<(T, U)> {
    loop {
        match v.pop_back() {
            Some((None, _)) => (),
            Some((Some(x), y)) => break Some((x, y)),
            None => break None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(solve_str("2333133121414131402").unwrap(), (1928, 2858));
    }
}
