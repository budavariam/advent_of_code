use std::collections::HashMap;

fn solution(input: &str) -> String {
    let mut items = HashMap::<u64, usize>::new();

    for line in input.lines() {
        if let Ok(num) = line.parse::<u64>() {
            *items.entry(num).or_insert(0) += 1;
        }
    }
    let mut entries: Vec<_> = items.iter().collect();
    entries.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));

    entries
        .into_iter()
        .rev()
        .take(3)
        .map(|(key, _count)| *key)
        .fold(1, |a, b| {
            a * b
        }).to_string()
}

fn main() {
    let input = aoc2026::read_input(env!("CARGO_MANIFEST_DIR"));
    let answer = solution(&input);

    println!("Answer: {}", answer);
}

#[cfg(test)]
mod main_tests;
