use common::itertools::count_iter;

pub type Input = Vec<usize>;

#[must_use]
pub fn parse_input(puzzle_input: &str) -> Input {
    puzzle_input
        .lines()
        .map(|line| line.parse::<usize>().unwrap())
        .collect()
}

fn get_top_counts(data: &[usize], top: bool, n: usize) -> Vec<(usize, usize)> {
    let counts = count_iter(data.iter());
    let mut sorted: Vec<_> = counts.iter().collect();
    if top {
        sorted.sort_by(|a, b| b.1.cmp(a.1));
    } else {
        sorted.sort_by(|a, b| a.1.cmp(b.1));
    }
    sorted
        .iter()
        .take(n)
        .map(|(id, count)| (***id, **count))
        .collect()
}

#[must_use]
pub fn part1(data: &Input) -> usize {
    let top_3 = get_top_counts(data, true, 3);
    top_3.iter().map(|(id, _)| *id).product()
}

#[must_use]
pub fn part2(data: &Input) -> usize {
    let bot_3: Vec<_> = get_top_counts(data, false, 3);
    bot_3.iter().map(|(id, _)| *id).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("../example.txt");

    #[test]
    fn parse_example() {
        assert_eq!(
            parse_input(EXAMPLE_INPUT),
            vec![
                57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76
            ]
        );
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse_input(EXAMPLE_INPUT)), 186_276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse_input(EXAMPLE_INPUT)), 193_050);
    }
}
