use day_02::part2;

#[test]
fn part2_example1() {
    assert_eq!(part2(&"rybryb"), 32);
}

#[test]
fn part2_example2() {
    assert_eq!(part2(&"vrvbvg"), 33);
}

#[test]
fn part2_example3() {
    assert_eq!(part2(&"groovyyoyo"), 55);
}

#[test]
fn part2_example4() {
    assert_eq!(part2(&"roygbvroygbvroygbv"), 103);
}
