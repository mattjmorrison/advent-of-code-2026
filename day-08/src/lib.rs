use std::collections::HashMap;

#[derive(Debug)]
struct Config<'a> {
    start: usize,
    length: usize,
    seed: &'a str,
}

pub fn part1(input: &str) -> String {
    let map: HashMap<&str, &str> = input
        .lines()
        .filter_map(|line| line.split_once(": "))
        .collect();

    let config = Config {
        start: map["Password start"].parse().unwrap(),
        length: map["Password length"].parse().unwrap(),
        seed: map["Seed"],
    };
    println!("{:?}", &config);

    let mut output = String::new();
    output.push_str(config.seed);
    // [0] + 1
    // [1] + 2
    // [3] + 3
    // [6] + 4
    let mut position = 0;
    let mut counter = 1;
    loop {
        // let add = &output.chars().skip(position).take(counter).collect::<String>();
        let add: String = output[position..position + counter].chars().rev().collect();
        println!("{:?} - len: {:?}, start: {:?}, len: {:?}, add: {:?}", output, output.len(), config.start, config.length, add);
        if output.len() >= config.start + config.length {
            break;
        }
        output.push_str(&add);
        position += 1;
        counter += 1;
    }

    return output.chars().skip(config.start - 1).take(config.length).collect();
}

pub fn part2(input: &str) -> i64 {
    return 0;
}
