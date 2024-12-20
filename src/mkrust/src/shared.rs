pub fn str_to_vec_vec<T>(instr: &str, map_char: impl Fn(char) -> T) -> Vec<Vec<T>> {
    instr
        .trim()
        .split('\n')
        .map(|line| line.chars().map(&map_char).collect())
        .collect()
}

pub fn in_bounds((r, c): (i32, i32), (nr, nc): (usize, usize)) -> bool {
    0 <= r && (r as usize) < nr && 0 <= c && (c as usize) < nc
}