
const pattern: &str = "roygbv";

pub fn part1(input: &str) -> i64 {
    let mut colors = pattern.chars().cycle();
    colors.next();
    let mut moves = 0;

    for chr in input.chars() {
        let position = colors.position(|c| c == chr).unwrap();
        moves += position + 1;
    }
    return i64::try_from(moves).unwrap();
}

pub fn part2(input: &str) -> i64 {
    let rotated = format!("{}{}", &pattern[1..], &pattern[..1]).chars().rev().collect::<String>();
    let result: String = rotated
        .chars()
        .map(|chr| {
            let count = input.chars().filter(|&c| c == chr).count();
            chr.to_string().repeat(count)
        })
        .collect();
    return part1(&result);
}
