use common::itertools::count_iter;

#[must_use]
pub fn parse_input(puzzle_input: &str) -> Vec<usize> {
    puzzle_input
        .lines()
        .map(|line| line.parse::<usize>().unwrap())
        .collect()
}

#[must_use]
pub fn part1(data: &[usize]) -> usize {
    let counts = count_iter(data.iter());
    let mut sorted: Vec<_> = counts.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));
    let top_3: Vec<_> = sorted.iter().take(3).collect();

    top_3.iter().map(|(id, _)| **id).product()
}

#[must_use]
pub fn part2(data: &[usize]) -> usize {
    let counts = count_iter(data.iter());
    let mut sorted: Vec<_> = counts.iter().collect();
    sorted.sort_by(|a, b| a.1.cmp(b.1));
    let bot_3: Vec<_> = sorted.iter().take(3).collect();

    bot_3.iter().map(|(id, _)| **id).product()
}
