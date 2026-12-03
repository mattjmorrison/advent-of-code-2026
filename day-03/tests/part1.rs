use day_03::part1;

#[test]
fn part1_example1() {
    assert_eq!(part1(&"#...#
.....
.....
.....
#...#"), 1);
}

#[test]
fn part1_example2() {
    assert_eq!(part1(&".#..#
.....
.....
.#..#
....."), 1);
}

#[test]
fn part1_example3() {
    assert_eq!(part1(&".....
.....
.##..
.##..
....."), 1);
}

#[test]
fn part1_example4() {
    assert_eq!(part1(&"#.###
.##.#
##.##
.#.#.
.##.#"), 1);
}

#[test]
fn part1_example5() {
    assert_eq!(part1(&"#..#
.##.
.##.
#..#"), 2);
}

#[test]
fn part1_example6() {
    assert_eq!(part1(&"#...#
.....
..#.#
.....
#.#.#"), 2);
}

#[test]
fn part1_example7() {
    assert_eq!(part1(&"#...#..
.......
..#...#
.......
#...#..
.......
..#...#"), 2);
}

#[test]
fn part1_example8() {
    assert_eq!(part1(&".##..
.##.#
.....
#.##.
..##."), 2);
}

#[test]
fn part1_example9() {
    assert_eq!(part1(&"#.#.#
.....
#.#.#
.....
#.#.#"), 5);
}

#[test]
fn part1_example10() {
    assert_eq!(part1(&"#####
#####
#####
#####
#####"), 30);
}
