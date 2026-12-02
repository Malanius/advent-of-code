use std::vec;

use cached::macros::cached;
use log::debug;

pub type Input = Vec<char>;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

#[must_use]
pub fn parse_input(puzzle_input: &str) -> Input {
    let input = puzzle_input.trim().chars().collect();
    debug!("parsed input: {input:?}");
    input
}

#[cached]
fn distance_to_next_waypoint(from: char, to: char) -> usize {
    let from_index = WAYPOINTS.iter().position(|&c| c == from).unwrap();
    let to_index = WAYPOINTS.iter().position(|&c| c == to).unwrap();
    let distance = if to_index == from_index {
        WAYPOINTS.len()
    } else if to_index >= from_index {
        to_index - from_index
    } else {
        WAYPOINTS.len() - (from_index - to_index)
    };
    debug!("distance from {from} to {to}: {distance}");
    distance
}

#[must_use]
pub fn part1(data: &Input) -> usize {
    let mut path = vec!['r'];
    path.extend(data); //input lacks the starting 'r' waypoint
    path.windows(2).fold(0, |acc, pair| {
        acc + distance_to_next_waypoint(pair[0], pair[1])
    })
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
        let expected: Input = vec!['o', 'b', 'b', 'v', 'b'];
        assert_eq!(parse_input(EXAMPLE_INPUT), expected);
    }

    #[test]
    fn part1_example_1() {
        let expected: usize = 16;
        assert_eq!(part1(&parse_input("obbvb")), expected);
    }

    #[test]
    fn part1_example_2() {
        let expected: usize = 11;
        assert_eq!(part1(&parse_input("roygbv")), expected);
    }

    #[test]
    fn part1_example_3() {
        let expected: usize = 30;
        assert_eq!(part1(&parse_input("vbgyor")), expected);
    }

    #[test]
    fn part1_example_4() {
        let expected: usize = 35;
        assert_eq!(part1(&parse_input("vvvvvv")), expected);
    }

    #[test]
    #[ignore = "not solved yet"]
    fn part2_example() {
        let expected: usize = todo!("part 2 answer from the puzzle text");
        assert_eq!(part2(&parse_input(EXAMPLE_INPUT)), expected);
    }
}
