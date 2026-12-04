pub fn breakdown(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();

    for p in 1..=chars.len() {
        let mut slots: Vec<Option<char>> = vec![None; p];
        let mut ok = true;

        for (i, &c) in chars.iter().enumerate() {
            if c == '?' {
                continue;
            }
            match slots[i % p] {
                None => slots[i % p] = Some(c),
                Some(existing) => {
                    if existing != c {
                        ok = false;
                        break;
                    }
                }
            }
        }

        if ok {
            return slots.iter().map(|s| s.unwrap_or('o')).collect();
        }
    }

    String::new()
}

pub fn part1(input: &str) -> i64 {
    let mut total = 0;
    for line in input.lines() {
        total += breakdown(&line).len()
    }
    return total.try_into().unwrap();
}

pub fn part2(input: &str) -> i64 {
    let new_input = input.replace('\n', "");
    return part1(&new_input);
}
