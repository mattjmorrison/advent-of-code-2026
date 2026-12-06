use std::collections::HashSet;

pub fn bksp(input: i64) -> i64 {
    let string = format!("{}", input);

    if string.len() == 1 {
        return 0;
    }
    return string[..string.len() - 1].parse().unwrap();
}

pub fn oct(input: i64) -> i64 {
    return format!("{:o}", &input)
        .parse::<i64>()
        .unwrap();
}

pub fn repl(input: i64, old: i64, new: i64) -> i64 {
    input
        .to_string()
        .replace(&old.to_string(), &new.to_string())
        .parse()
        .unwrap()
}

pub fn div(input: i64, number: i64) -> i64{
    return input / number;
}

pub fn mult(input: i64, number: i64) -> i64 {
    return input * number;
}

pub fn number(input: i64, number: i64) -> i64 {
    if input == 0 {
        return number;
    }
    return format!("{}{}", input, number).parse().unwrap();
}

fn apply(value: i64, token: &str) -> i64 {
    let p = token.trim_start_matches('[').trim_end_matches(']');

    if p == "oct" {
        oct(value)
    } else if p == "bksp" {
        bksp(value)
    } else if let Some(n) = p.strip_prefix('*') {
        mult(value, n.parse().unwrap())
    } else if let Some(n) = p.strip_prefix('/') {
        div(value, n.parse().unwrap())
    } else if let Some((old, new)) = p.split_once("->") {
        repl(value, old.parse().unwrap(), new.parse().unwrap())
    } else {
        number(value, p.parse().unwrap())
    }
}

fn apply2(value: i64, token: &str) -> i64 {
    let p = token.trim_start_matches('[').trim_end_matches(']');

    let result = if p == "oct" {
        oct(value)
    } else if p == "bksp" {
        bksp(value)
    } else if let Some(n) = p.strip_prefix('*') {
        mult(value, n.parse().unwrap())
    } else if let Some(n) = p.strip_prefix('/') {
        div(value, n.parse().unwrap())
    } else if let Some((old, new)) = p.split_once("->") {
        repl(value, old.parse().unwrap(), new.parse().unwrap())
    } else {
        number(value, p.parse().unwrap())
    };
    if result >= 10000 {
        return value;
    }
    result
}

pub fn part1(input: &str) -> i64 {
    let buttons: Vec<&str> = input.split_whitespace().collect();
    let mut seen = HashSet::new();

    for a in &buttons {
        for b in &buttons {
            for c in &buttons {
                seen.insert(apply2(apply2(apply2(0, a), b), c));
            }
        }
    }

    seen.iter().sum()
}

pub fn part2(input: &str) -> i64 {
    let buttons: Vec<&str> = input.split_whitespace().collect();
    let mut seen = HashSet::new();
    let mut todo: Vec<i64> = vec![0];
    seen.insert(0);
    while let Some(value) = todo.pop() {
        for button in &buttons {
            let next = apply2(value, button);
            if !seen.contains(&next) {
                seen.insert(next);
                todo.push(next);
            }
        }
    }
    seen.iter().sum()
}
