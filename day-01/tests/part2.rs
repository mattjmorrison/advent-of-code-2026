use day_01::part2;

const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";


#[test]
fn part2_example() {
    assert_eq!(part2(&EXAMPLE), 193050);
}
