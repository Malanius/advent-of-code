//! Regression tests against the real puzzle input, filled in once an answer is accepted.
//! Example-based tests live next to the code in `src/lib.rs`.

use aoc_2026_day_01::{parse_input, part1, part2};

const DATA_INPUT: &str = include_str!("../data.txt");

#[test]
fn part1_data() {
    assert_eq!(part1(&parse_input(DATA_INPUT)), 164_978_112);
}

#[test]
fn part2_data() {
    assert_eq!(part2(&parse_input(DATA_INPUT)), 115_458_408);
}
