use std::vec;

use cached::macros::cached;
use common::itertools::count_iter;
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

pub fn find_farthest_wp(curr: &char, rem: &Vec<&char>) -> (usize, char) {
    let mut fart_dist = 0;
    let mut fart_wp = 'r';
    for wp in rem {
        let dist = distance_to_next_waypoint(*curr, **wp);
        if dist > fart_dist {
            fart_dist = dist;
            fart_wp = **wp;
        }
    }
    debug!("farthest from {curr} in {rem:?} is '{fart_wp}' at distance {fart_dist}");
    (fart_dist, fart_wp)
}

#[must_use]
pub fn part2(data: &Input) -> usize {
    let mut wp_counts = count_iter(data);
    debug!("WP counts: {:?}", wp_counts);
    let mut current_wp = 'r';
    let mut distance = 0;

    while !wp_counts.is_empty() {
        let rem: Vec<_> = wp_counts.keys().copied().collect();
        let (fart_dist, fart_wp) = find_farthest_wp(&current_wp, &rem);
        let count = wp_counts.remove(&fart_wp).unwrap();
        distance += fart_dist + (count - 1) * WAYPOINTS.len();
        current_wp = fart_wp;
        debug!(
            "current WP: {current_wp}, distance: {distance}, remaining: {:?}",
            wp_counts
        );
    }

    distance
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
    fn part2_example_1() {
        let expected: usize = 32;
        assert_eq!(part2(&parse_input("rybryb")), expected);
    }

    #[test]
    fn part2_example_2() {
        let expected: usize = 33;
        assert_eq!(part2(&parse_input("vrvbvg")), expected);
    }

    #[test]
    fn part2_example_3() {
        let expected: usize = 55;
        assert_eq!(part2(&parse_input("groovyyoyo")), expected);
    }

    #[test]
    fn part2_example_4() {
        let expected: usize = 103;
        assert_eq!(part2(&parse_input("roygbvroygbvroygbv")), expected);
    }
}
