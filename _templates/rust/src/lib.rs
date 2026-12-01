use log::debug;

pub type Input = Vec<isize>;

#[must_use]
pub fn parse_input(puzzle_input: &str) -> Input {
    let input = puzzle_input
        .lines()
        .map(|line| line.parse().unwrap())
        .collect();
    debug!("parsed input: {input:?}");
    input
}

#[must_use]
pub fn part1(data: &Input) -> usize {
    todo!()
}

#[must_use]
pub fn part2(data: &Input) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("../example.txt");

    #[test]
    fn parse_example() {
        let expected: Input = todo!("parsed example input");
        assert_eq!(parse_input(EXAMPLE_INPUT), expected);
    }

    #[test]
    #[ignore = "not solved yet"]
    fn part1_example() {
        let expected: usize = todo!("part 1 answer from the puzzle text");
        assert_eq!(part1(&parse_input(EXAMPLE_INPUT)), expected);
    }

    #[test]
    #[ignore = "not solved yet"]
    fn part2_example() {
        let expected: usize = todo!("part 2 answer from the puzzle text");
        assert_eq!(part2(&parse_input(EXAMPLE_INPUT)), expected);
    }
}
