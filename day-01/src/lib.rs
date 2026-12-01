use std::collections::HashMap;
use itertools::Itertools;


fn count(numbers: &[i64]) -> HashMap<i64, usize> {
    let mut map = HashMap::new();

    for &number in numbers {
        *map.entry(number).or_insert(0) += 1;
    }

    return map;
}

fn get_top(counts: &HashMap<i64, usize>, amount: usize) -> Vec<i64> {

    let tops: Vec<i64> = counts
    .into_iter()
    .sorted_by(|a, b| b.1.cmp(&a.1))
    .take(amount)
    .map(|(k, _)| *k)
    .collect();

    return tops;
}

fn get_bottom(counts: &HashMap<i64, usize>, amount: usize) -> Vec<i64> {

    let tops: Vec<i64> = counts
    .into_iter()
    .sorted_by(|a, b| a.1.cmp(&b.1))
    .take(amount)
    .map(|(k, _)| *k)
    .collect();

    return tops;
}


pub fn part1(input: &str) -> i64 {
    let numbers: Vec<i64> = input
        .split('\n')
        .map(|s| s.parse().unwrap())
        .collect();

    let counts: HashMap<i64, usize> = count(&numbers);
    let tops: &Vec<i64> = &get_top(&counts, 3);
    let sum: i64 = tops.iter().product();
    return sum;
}

pub fn part2(input: &str) -> i64 {
    let numbers: Vec<i64> = input
        .split('\n')
        .map(|s| s.parse().unwrap())
        .collect();

    let counts: HashMap<i64, usize> = count(&numbers);
    let tops: &Vec<i64> = &get_bottom(&counts, 3);
    let sum: i64 = tops.iter().product();
    return sum;
}
