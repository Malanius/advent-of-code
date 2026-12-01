use aoc_{{YEAR}}_day_{{DAY}}::{parse_input, part1, part2};
use common::perf;

fn main() {
    let puzzle_input = common::init(include_str!("../example.txt"), include_str!("../data.txt"));
    let data = parse_input(puzzle_input);
    println!("Part 1: {}", perf!(part1(&data)));
    println!("Part 2: {}", perf!(part2(&data)));
}
