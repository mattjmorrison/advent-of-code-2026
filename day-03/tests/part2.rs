use day_03::part2;

#[test]
fn part2_example1() {
    assert_eq!(part2(&"
#...#
.....
.....
.....
#...#
".trim()), 1);
}

#[test]
fn part2_example2() {
    assert_eq!(part2(&"
.#...
....#
.....
#....
...#.
".trim()), 1);
}

#[test]
fn part2_example3() {
    assert_eq!(part2(&"
..#..
.....
#...#
.....
..#..
".trim()), 1);
}

#[test]
fn part2_example4() {
    assert_eq!(part2(&"
....#..
.......
#......
.......
......#
.......
..#....
".trim()), 1);
}

#[test]
fn part2_example5() {
    assert_eq!(part2(&"
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
".trim()), 6);
}

#[test]
fn part2_example6() {
    assert_eq!(part2(&"
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
".trim()), 6);
}

#[test]
fn part2_example7() {
    assert_eq!(part2(&"
#.###
.##.#
##.##
.#.#.
.##.#
".trim()), 5);
}

#[test]
fn part2_example9() {
    assert_eq!(part2(&"
#######
#######
#######
#######
#######
#######
#######
".trim()), 196);
}
