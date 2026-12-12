use std::collections::{HashMap,VecDeque};

    // | takes 2 microseconds to print.
    // - takes 3 microseconds to print.
    // F takes 5 microseconds to print.
    // 7 takes 7 microseconds to print.
    // L takes 11 microseconds to print.
    // J takes 13 microseconds to print.

const VALUES: [(char, u64); 6] = [
    ('|', 2), ('-', 3), ('F', 5), ('7', 7), ('L', 11), ('J', 13),
];
const DELTAS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
const OPPOSITE: [usize; 4] = [1, 0, 3, 2];
const SHAPES: [char; 6] = ['|', '-', 'F', '7', 'L', 'J'];

pub fn score(input: &str) -> i64 {
    return 0;
}

fn connections(c: char) -> Option<[bool; 4]> {
    match c {
        '|' => Some([true, true, false, false]),
        '-' => Some([false, false, true, true]),
        'F' => Some([false, true, false, true]),
        '7' => Some([false, true, true, false]),
        'L' => Some([true, false, false, true]),
        'J' => Some([true, false, true, false]),
        _ => None,
    }
}

fn neighbor(grid: &[Vec<char>], r: usize, c: usize, d: usize) -> Option<char> {
    let nr = r as isize + DELTAS[d].0;
    let nc = c as isize + DELTAS[d].1;
    if nr < 0 || nc < 0 {
        return None;
    }
    grid.get(nr as usize)?.get(nc as usize).copied()
}

fn fits(grid: &[Vec<char>], r: usize, c: usize, shape: char) -> bool {
    let conn = connections(shape).unwrap();
    for d in 0..4 {
        let n = neighbor(grid, r, c, d);
        let n_points_here = n
            .and_then(connections)
            .map_or(false, |nc| nc[OPPOSITE[d]]);
        if conn[d] {
            match n {
                None | Some('#') => return false,
                Some('.') => {}
                Some(_) if !n_points_here => return false,
                _ => {}
            }
        } else if n_points_here {
            return false;
        }
    }
    true
}

pub fn repair(input: &str) -> String {
    let mut grid: Vec<Vec<char>> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| l.chars().collect())
        .collect();

    loop {
        let mut changed = false;
        for r in 0..grid.len() {
            for c in 0..grid[r].len() {
                if grid[r][c] != '.' {
                    continue;
                }
                let candidates: Vec<char> = SHAPES
                    .iter()
                    .copied()
                    .filter(|&s| fits(&grid, r, c, s))
                    .collect();
                if candidates.len() == 1 {
                    grid[r][c] = candidates[0];
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }

    grid.iter()
        .map(|row| row.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn part1(input: &str) -> i64 {
    
    let mut queue: VecDeque<(usize, usize)> = VecDeque::new();

    let vals = HashMap::from(VALUES);
    let mut row_multiplier = 0;
    let mut total = 0;

    let new_input = repair(&input);

    for line in new_input.lines() {
        println!("{:?}", line);
        let mut column_multiplier = 0;
        for symbol in line.chars() {
            let new_total = 1 + row_multiplier + column_multiplier;
            column_multiplier += 1000;
            if symbol == '#' {
                continue
            }
            if symbol == '.' {
                continue
            }
            println!(
                "(1 + {:?} + {:?}) * {:?}",
                row_multiplier,
                column_multiplier,
                vals[&symbol]
            );
            total += new_total * vals[&symbol];
        }
        row_multiplier += 1;
    }
    return total.try_into().unwrap();
}

pub fn part2(input: &str) -> i64 {
    return 0;
}
