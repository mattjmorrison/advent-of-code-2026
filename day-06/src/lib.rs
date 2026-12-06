use std::collections::{HashMap, HashSet, VecDeque};


pub fn search<'a>(
    graph: &HashMap<&'a str, HashSet<&'a str>>,
    start: &'a str,
) -> HashMap<&'a str, usize> {
    let mut dist: HashMap<&str, usize> = HashMap::new();
    let mut queue: VecDeque<&str> = VecDeque::new();
    dist.insert(start, 0);
    queue.push_back(start);

    while let Some(node) = queue.pop_front() {
        let d = dist[&node];
        if let Some(neighbors) = graph.get(&node) {
            for &next in neighbors {
                if !dist.contains_key(&next) {
                    dist.insert(next, d + 1);
                    queue.push_back(next);
                }
            }
        }
    }
    dist
}

pub fn find_corners<'a>(groups: &HashMap<&'a str, HashSet<&'a str>>) -> Vec<&'a str> {
    return groups
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| *k)
        .collect();
}

pub fn build_groups(input: &str) -> HashMap<&str, HashSet<&str>> {
    let mut groups: HashMap<&str, HashSet<&str>> = HashMap::new();
    let lines: Vec<&str> = input.lines().collect();
    for line in &lines {
        let (id, rels) = line.split_once('-').unwrap();
        for rel in rels.split(',') {
            groups.entry(id).or_default().insert(rel);
            groups.entry(rel).or_default().insert(id);
        }
    }
    return groups;
}

pub fn part1(input: &str) -> i64 {
    let groups: HashMap<&str, HashSet<&str>> = build_groups(&input);
    let corners: Vec<&str> = find_corners(&groups);

    println!("{:?}", corners);

    let mut merged: HashMap<&str, Vec<usize>> = HashMap::new();
    for corner in corners {
        let dist = search(&groups, corner);
        for (cell, d) in dist {
            merged.entry(cell).or_default().push(d);
        }
    }
    for (mk, mv) in &merged {
        if mv.iter().all(|&item| item == mv[0]) {
            println!("{:?}", mv);
            return mk.parse().unwrap();
        }
    }
    // println!("{:?}", &merged);

    return 0;
}

pub fn orientations(x: i64, y: i64) -> [(i64, i64); 8]{
    return [
        (x, y), (-x, y), (x, -y), (-x, -y),
        (y, x), (-y, x), (y, -x), (-y, -x)
    ];
}

pub fn part2(input: &str, anchors: &HashMap<&str, (i64, i64)>, target: &str) -> String {
    let groups: HashMap<&str, HashSet<&str>> = build_groups(&input);
    let corners: Vec<&str> = find_corners(&groups);
    let first_corner_dist = search(&groups, corners[0]);

    // println!("{:?}", first_corner_dist);

    let adjacent_corner = first_corner_dist
        .iter()
        .filter(|&(k, &v)| v > 0 && corners.contains(k))
        .min_by_key(|&(_, &v)| v)
        .map(|(&k, &v)| (k, v))
        .unwrap();

    // println!("{:?}", adjacent_corner);
    let adjacent_corner_dist = search(&groups, adjacent_corner.0);
    // println!("{:?}", adjacent_corner_dist);

    let width = first_corner_dist[&adjacent_corner.0];
    // println!("Grid Width: {:?}", width);

    let coords: HashMap<&str, (i64, i64)> = first_corner_dist
        .iter()
        .map(|(&k, &v)| {
            let da = v as i64;
            let db = adjacent_corner_dist[&k] as i64;
            let w = width as i64;
            (
                k,
                (
                    (da - db + w) / 2,
                    (da + db - w) / 2
                )
            )
        }
        )
        .collect();

    println!("Coords: {:?}", coords);
    println!("Anchors: {:?}", anchors);
    let mut all_diffs: Vec<[(i64, i64); 8]> = Vec::new();
    for anchor in anchors {
        println!("Anchor {:?} - {:?}", anchor.0, coords[anchor.0]);

        let (x, y) = coords[anchor.0];

        let calcs = orientations(x, y);
        // println!("{:?}", &calcs);
        let (bx, by) = *anchor.1;
        let diffs = calcs.map(|(ax, ay)| (bx - ax, by - ay));
        println!("{:?}", &diffs);
        all_diffs.push(diffs);
    }

    let matches = (0..8).find(|&i| all_diffs.iter().all(|d| d[i] == all_diffs[0][i])).unwrap();
    println!("Matches: {:?}", matches);
    println!("Coords: {:?}", all_diffs[0][matches]);

    println!("Target Coords: {:?}", coords[target]);
    let target_orientation = orientations(coords[target].0, coords[target].1);
    let (answer_x, answer_y) = (
        target_orientation[matches].0 + all_diffs[0][matches].0,
        target_orientation[matches].1 + all_diffs[0][matches].1
    );
    println!("Answer: {:?}, {:?}", answer_x, answer_y);

    return format!("{:?},{:?}", answer_x, answer_y);
}
