#[must_use]
pub fn parse_input(puzzle_input: &str) -> Vec<isize> {
    return puzzle_input.lines().map(|line| line.parse::<isize>().unwrap()).collect();
}

#[must_use]
pub fn part1(data: &Vec<isize>) -> usize {
    0
}

#[must_use]
pub fn part2(data: &Vec<isize>) -> isize {
    0
}
