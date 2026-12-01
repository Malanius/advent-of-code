pub type Input = Vec<isize>;

#[must_use]
pub fn parse_input(puzzle_input: &str) -> Input {
    puzzle_input
        .lines()
        .map(|line| line.parse().unwrap())
        .collect()
}

#[must_use]
pub fn part1(data: &Input) -> usize {
    todo!()
}

#[must_use]
pub fn part2(data: &Input) -> usize {
    todo!()
}
