use day_06::part1;

#[test]
fn part1_example1() {
    assert_eq!(part1(&"
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3".trim()), 6);
}
