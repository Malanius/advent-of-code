use aoc_2026_day_01::{parse_input, part1, part2};

static EXAMPLE_INPUT: &str = include_str!("../example.txt");
static DATA_INPUT: &str = include_str!("../data.txt");

#[test]
fn test_parse_example() {
    assert_eq!(
        parse_input(EXAMPLE_INPUT),
        vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76
        ]
    );
}

#[test]
fn test_part1_example() {
    assert_eq!(part1(&parse_input(EXAMPLE_INPUT)), 186_276);
}

#[test]
fn test_part1_data() {
    assert_eq!(part1(&parse_input(DATA_INPUT)), 164_978_112);
}

#[test]
fn test_part2_example() {
    assert_eq!(part2(&parse_input(EXAMPLE_INPUT)), 193_050);
}

// #[test]
// fn test_part2_data() {
//     panic!("not implemented");
// }
