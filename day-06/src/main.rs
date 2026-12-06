use day_06::{part1, part2};
use std::collections::HashMap;

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    let text = std::fs::read_to_string(path).unwrap();
    let input = text.trim();
    println!("{}", part1(&input));
    let anchors: HashMap<&str, (i64, i64)> = HashMap::from([
        ("1", (47, 30)),
        ("2", (29, 59)),
        ("3", (56, 35)),
    ]);
    println!("{}", part2(&input, &anchors, "2026"));
}
