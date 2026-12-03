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
}

fn solution(program: &str) -> String {
    let mut position = 0;
    let mut distance = 0;

    for c in program.chars() {
        let Some(target) = Color::from_char(c) else {
            panic!("Invalid color: {c}");
        };
        let target = target as isize;
        let step = (target - position).rem_euclid(6);
        distance += if step == 0 { 6 } else { step };
        position = (position + step).rem_euclid(6);
    }

    distance.to_string()
}

fn main() {
    let input = aoc2026::read_input(env!("CARGO_MANIFEST_DIR"));
    let answer = solution(&input);

    println!("Answer: {}", answer);
}

#[cfg(test)]
mod main_tests;
