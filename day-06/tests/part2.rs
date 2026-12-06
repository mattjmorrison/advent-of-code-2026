use day_06::part2;
use std::collections::HashMap;

#[test]
fn part2_example1() {
    let anchors: HashMap<&str, (i64, i64)> = HashMap::from([
        ("1", (11, 20)),
        ("2", (10, 22)),
        ("3", (12, 20)),
    ]);

    assert_eq!(part2("
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3".trim(), &anchors, "7"), "12,22");
}
