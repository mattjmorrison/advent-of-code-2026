use day_08::part1;

#[test]
fn part1_example() {
    assert_eq!(part1(&"
Seed: abcde
Password start: 60
Password length: 8"), "dceacbed");
}

#[test]
fn part1_example_1() {
    assert_eq!(part1(&"
Seed: abcde
Password start: 1
Password length: 6"), "abcdea");
}

#[test]
fn part1_example_2() {
    assert_eq!(part1(&"
Seed: abcde
Password start: 1
Password length: 8"), "abcdeacb");
}

#[test]
fn part1_example_3() {
    assert_eq!(part1(&"
Seed: abcde
Password start: 1
Password length: 11"), "abcdeacbedc");
}

#[test]
fn part1_example_4() {
    assert_eq!(part1(&"
Seed: abcde
Password start: 1
Password length: 15"), "abcdeacbedccaed");
}
