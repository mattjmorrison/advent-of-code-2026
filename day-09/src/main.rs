use day_09::{part1, part2};

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    let text = std::fs::read_to_string(path).unwrap();
    let input = text.trim();
    println!("{}", part1(&input));
    println!("{}", part2(&input));
}
