use itertools::Itertools;
use itertools::iproduct;
use std::collections::HashSet;

pub fn part1(input: &str) -> i64 {
    let mut squares = 0;
    let grid: Vec<Vec<char>> = input
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    for (ri, row) in grid.iter().enumerate() {
        let trees: Vec<[usize; 2]> = row
            .iter()
            .enumerate()
            .filter(|&(_, &c)| c == '#')
            .map(|(i, _)| i)
            .array_combinations::<2>()
            .collect();

        for [tree_1, tree_2] in &trees {
            // println!("row:{:?} x:{:?} y:{:?}", ri, tree_1, tree_2);
            let new_row = grid.get(ri + (tree_2 - tree_1));
            // println!("New Row: {:?}", new_row);

            let one = new_row.and_then(|row| row.get(*tree_1)) == Some(&'#');
            let two = new_row.and_then(|row| row.get(*tree_2)) == Some(&'#');
            // println!("{:?} - {:?}", one, two);
            if one && two {
                squares += 1;
            }
        }

    }

    // println!("{:?}", grid);
    println!("{:?}", squares);
    return squares;
}

fn position(position: usize, row: &[char]) -> Vec<(usize, usize)> {
    row.iter()
        .enumerate()
        .filter(|&(_, &c)| c == '#')
        .map(|(i, _)| (position, i))
        .collect()
}

pub fn part2(input: &str) -> i64 {
    let mut found = HashSet::new();
    let grid: Vec<Vec<char>> = input
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    for (ri, row) in grid.iter().enumerate() {
        let r1_pos = position(ri, row);
        for (ri2, other) in grid.iter().enumerate().skip(ri + 1) {
            let r2_pos = position(ri2, other);
            let pairs: Vec<((usize, usize), (usize, usize))> = iproduct!(&r1_pos, &r2_pos)
                .map(|(&r1, &r2)| (r1, r2))
                .collect();
            // println!("Pairs: {:?}", pairs);
            for pair in &pairs {
                let ((x1, y1), (x2, y2)) = *pair;
                let (x1, y1, x2, y2) = (x1 as i64, y1 as i64, x2 as i64, y2 as i64);
                let y_diff = -1 * (x2 - x1);
                let x_diff = y2 - y1;
                let corner1 = (x1 + x_diff, y1 + y_diff);
                let corner2 = (x2 + x_diff, y2 + y_diff);
                let a = grid.get(corner1.0 as usize).and_then(|row| row.get(corner1.1 as usize));
                let b = grid.get(corner2.0 as usize).and_then(|row| row.get(corner2.1 as usize));
                if a == Some(&'#') && b == Some(&'#') {
                    println!("{:?}, {:?}", corner1, corner2);
                    let mut corners = [(x1, y1), (x2, y2), corner1, corner2];
                    corners.sort();
                    found.insert(corners);
                }
                // println!("Pair: {:?} - ({:?}, {:?}) - ({:?}, {:?})", pair, y_diff, x_diff, x1 + x_diff, y1 + y_diff);
            }
        }


    }

    // squares /= 2;

    // println!("{:?}", grid);
    return found.len() as i64;
}
