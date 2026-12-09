use regex::Regex;
use std::collections::{HashMap, VecDeque};

#[derive(Debug)]
pub struct Instruction {
    location: String,
    expr: Expr,     // what it's defined as
}

#[derive(Debug)]
enum Expr {
    Coords(i64, i64),
    Distance(String, i64, i64),
    Between(String, String),
    Reflection(String, String),
}

impl Expr {
    fn deps(&self) -> Vec<&String> {
        match self {
            Expr::Coords(..) => vec![],
            Expr::Distance(target, ..) => vec![target],
            Expr::Between(target1, target2) => vec![target1, target2],
            Expr::Reflection(target1, target2) => vec![target1, target2]
        }

    }

    fn eval(&self, values: &HashMap<String, (i64, i64)>) -> Option<(i64, i64)> {
        match self {
            Expr::Coords(x, y) => {
                // println!("In Coords");
                Some((*x, *y))
            }
            Expr::Distance(target, x, y) => {
                // println!("In Distance");
                let (tx, ty) = values.get(target)?;
                Some((tx + x, ty + y))
            },
            Expr::Between(target1, target2) => {
                // println!("In Between");
                let (tx1, ty1) = values.get(target1)?;
                let (tx2, ty2) = values.get(target2)?;
                Some(((tx1 + tx2) / 2, (ty1 + ty2) / 2))
            },
            Expr::Reflection(center, target) => {
                // println!("In Reflection");
                let (cx, cy) = values.get(center)?;
                let (tx, ty) = values.get(target)?;
                Some(((cx * 2) - tx, (cy * 2) - ty))
            }
        }
    }
}

pub fn parse(input: &str) -> Vec<Instruction> {
    let mut instructions: Vec<Instruction> = Vec::new();

    let is_coords = Regex::new(r"^(?P<location>\w+) is at (?P<x>\d+),(?P<y>\d+)$").unwrap();
    let is_distance = Regex::new(r"^(?P<location>\w+) is (?P<x>[-+]\d+),(?P<y>[-+]\d+) from (?P<target>\w+)$").unwrap();
    let is_between = Regex::new(r"^(?P<location>\w+) is between (?P<target1>\w+) and (?P<target2>\w+)$").unwrap();

    for line in input.lines() {
        if let Some(c) = is_coords.captures(line) {
            instructions.push(Instruction {
                location: c["location"].to_string(),
                expr: Expr::Coords(
                    c["x"].parse().unwrap(),
                    c["y"].parse().unwrap(),
                )
            })
        } else if let Some(c) = is_distance.captures(line) {
            instructions.push(Instruction {
                location: c["location"].to_string(),
                expr: Expr::Distance(
                    c["target"].to_string(),
                    c["x"].parse().unwrap(),
                    c["y"].parse().unwrap()
                )
            })
        } else if let Some(c) = is_between.captures(line) {
            instructions.push(Instruction {
                location: c["location"].to_string(),
                expr: Expr::Between(
                    c["target1"].to_string(),
                    c["target2"].to_string(),
                )
            })
        } else {
            println!("UNKNOWN!!! {:?}", line);
        }
    }
    // println!("{:?}", instructions);
    return instructions;
}

pub fn parse2(input: &str) -> Vec<Instruction> {
    let mut instructions: Vec<Instruction> = Vec::new();

    let is_coords = Regex::new(r"^(?P<location>\w+) is at (?P<x>\d+),(?P<y>\d+)$").unwrap();
    let is_distance = Regex::new(r"^(?P<location>\w+) is (?P<x>[-+]\d+),(?P<y>[-+]\d+) from (?P<target>\w+)$").unwrap();
    let is_between = Regex::new(r"^(?P<location>\w+) is between (?P<target1>\w+) and (?P<target2>\w+)$").unwrap();

    for line in input.lines() {
        if let Some(c) = is_coords.captures(line) {
            instructions.push(Instruction {
                location: c["location"].to_string(),
                expr: Expr::Coords(
                    c["x"].parse().unwrap(),
                    c["y"].parse().unwrap(),
                )
            })
        } else if let Some(c) = is_distance.captures(line) {
            let x: i64 = c["x"].parse().unwrap();
            let y: i64 = c["y"].parse().unwrap();
            instructions.push(Instruction {
                location: c["location"].to_string(),
                expr: Expr::Distance(c["target"].to_string(), x, y)
            });
            instructions.push(Instruction {
                location: c["target"].to_string(),
                expr: Expr::Distance(c["location"].to_string(), -x, -y)
            });
        } else if let Some(c) = is_between.captures(line) {
            // D is between E and B
            // B.x = 2 * D.x - E.x
            // B.y = 2 * D.y - E.y
            // E.x = 2 * w.x - B.x
            // E.y = 2 * D.y - B.y
            instructions.push(Instruction {
                location: c["location"].to_string(),
                expr: Expr::Between(
                    c["target1"].to_string(),
                    c["target2"].to_string(),
                )
            });
            instructions.push(Instruction {
                location: c["target2"].to_string(),
                expr: Expr::Reflection(
                    c["location"].to_string(),
                    c["target1"].to_string(),
                )
            });
            instructions.push(Instruction {
                location: c["target1"].to_string(),
                expr: Expr::Reflection(
                    c["location"].to_string(),
                    c["target2"].to_string(),
                )
            });
        } else {
            println!("UNKNOWN!!! {:?}", line);
        }
    }
    // println!("{:?}", instructions);
    return instructions;
}

pub fn sort_instructions<'a>(instructions: &'a [Instruction], answer: &'a str) -> Vec<&'a Instruction> {
    let mut queue: VecDeque<&String> = VecDeque::new();
    let mut new_instructions: HashMap<&str, Vec<&Instruction>> = HashMap::new();
    let destination: Vec<&Instruction> = instructions.iter().filter(|i| i.location == answer).collect();
    queue.extend(destination.iter().flat_map(|v| v.expr.deps()));
    new_instructions.insert(&answer, destination);

    // dist.insert(start, 0);
    // queue.push_back(start);
    //
    while let Some(node) = queue.pop_front() {
        if new_instructions.contains_key(node.as_str()){
            continue;
        }
        let targets: Vec<&Instruction> = instructions.iter().filter(|i| i.location == node.as_str()).collect();
        queue.extend(targets.iter().flat_map(|v| v.expr.deps()));
        new_instructions.insert(node, targets);
    }
    return new_instructions.into_values().flatten().collect();
}

pub fn find_coords(instructions: &Vec<Instruction>, answer: &str) -> String {
    let mut locations = HashMap::new();
    let mut pending: Vec<&Instruction> = sort_instructions(&instructions, &answer);
    let mut loop_control_max: i64 = 10000;
    loop {
        loop_control_max -= 1;
        if loop_control_max < 0 {
            // println!("Something's gone wrong - {:?}", &pending);
            break
        }

        pending.retain(|instruction|
            match instruction.expr.eval(&locations) {
                Some((x, y)) => {
                    // println!("Solved for {:?} - {:?}, {:?}", instruction.location, x, y);
                    loop_control_max = 10;
                    locations.insert(instruction.location.clone(), (x, y));
                    false
                }
                None => {
                    // println!("Mystery - {:?}", instruction.location);
                    // println!("Current: {:?}", locations);
                    true
                }
            }
        );
        // println!("Result: {:?}", locations.get(answer));

        if pending.is_empty() {
            println!("We're Done");
            break;
        }
    }
    let (x, y) = locations[answer];
    return format!("{:?},{:?}", x, y);
}

pub fn part1(input: &str, answer: &str) -> String {
    let unsorted: Vec<Instruction> = parse(&input);
    return find_coords(&unsorted, &answer);
}

pub fn part2(input: &str, answer: &str) -> String {
    let unsorted: Vec<Instruction> = parse2(&input);
    return find_coords(&unsorted, &answer);
}

