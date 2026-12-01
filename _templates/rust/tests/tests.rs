//! Regression tests against the real puzzle input, filled in once an answer is accepted.
//! Example-based tests live next to the code in `src/lib.rs`.

use aoc_{{YEAR}}_day_{{DAY}}::{parse_input, part1, part2};

const DATA_INPUT: &str = include_str!("../data.txt");

#[test]
#[ignore = "no accepted answer yet"]
fn part1_data() {
    let expected: usize = todo!("accepted part 1 answer");
    assert_eq!(part1(&parse_input(DATA_INPUT)), expected);
}

#[test]
#[ignore = "no accepted answer yet"]
fn part2_data() {
    let expected: usize = todo!("accepted part 2 answer");
    assert_eq!(part2(&parse_input(DATA_INPUT)), expected);
}
