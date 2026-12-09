use day_07::{part1, part2};

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    let text = std::fs::read_to_string(path).unwrap();
    let input = text.trim();
    println!("Part 1 Answer: {}", part1(&input, "SHOVEL"));
    println!("Part 2 Answer: {}", part2(&input, "X"));
}
