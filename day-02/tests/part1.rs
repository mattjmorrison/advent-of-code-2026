use day_02::part1;

const EXAMPLE_1: &str = "roygbv";
const EXAMPLE_2: &str = "vbgyor";
const EXAMPLE_3: &str = "vvvvvv";


#[test]
fn part1_example1() {
    assert_eq!(part1(&EXAMPLE_1), 11);
}

#[test]
fn part1_example2() {
    assert_eq!(part1(&EXAMPLE_2), 30);
}

#[test]
fn part1_example3() {
    assert_eq!(part1(&EXAMPLE_3), 35);
}
