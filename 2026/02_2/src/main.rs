use std::collections::HashMap;

#[derive(PartialEq, PartialOrd, Eq, Ord, Hash, Clone, Copy, Debug)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Color {
    fn from_char(c: char) -> Option<Color> {
        match c {
            'r' => Some(Color::Red),
            'o' => Some(Color::Orange),
            'y' => Some(Color::Yellow),
            'g' => Some(Color::Green),
            'b' => Some(Color::Blue),
            'v' => Some(Color::Violet),
            _ => None,
        }
    }
    fn from_num(c: isize) -> Option<Color> {
        match c {
            0 => Some(Color::Red),
            1 => Some(Color::Orange),
            2 => Some(Color::Yellow),
            3 => Some(Color::Green),
            4 => Some(Color::Blue),
            5 => Some(Color::Violet),
            _ => None,
        }
    }
}

fn solution(program: &str) -> String {
    let mut position: isize = 0;
    let mut distance = 0;

    let mut histogram: HashMap<Color, usize> = HashMap::new();
    for c in program.chars() {
        let Some(target) = Color::from_char(c) else {
            panic!("Invalid color: {c}");
        };
        *histogram.entry(target).or_insert(0) += 1;
    }

    // println!("histogram: {:?}", histogram);
    for _ in 0..program.len() {
        for k in 0..=5 {
            let current = position % 6;
            let Some(target) = Color::from_num((current - k).rem_euclid(6)) else {
                panic!("Invalid color: {current}");
            };
            let target_id = target as isize;
            if let Some(count) = histogram.get(&target)
                && *count > 0
            {
                let step = (target_id - current).rem_euclid(6);
                distance += if step == 0 { 6 } else { step };
                position = (position + step).rem_euclid(6);
                *histogram
                    .get_mut(&target)
                    .unwrap_or_else(|| panic!("Missing color: {target:?}")) -= 1;
                break;
            }
        }
    }

    distance.to_string()
}

fn main() {
    let input = aoc2026::read_input(env!("CARGO_MANIFEST_DIR"));
    let answer = solution(input.trim());

    println!("Answer: {}", answer);
}

#[cfg(test)]
mod main_tests;
