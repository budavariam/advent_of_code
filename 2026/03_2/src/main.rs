use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Coord {
    y: isize,
    x: isize,
}

fn collect_trees(input: &str) -> (Vec<Coord>, HashSet<Coord>) {
    let mut tree: Vec<Coord> = Vec::new();
    let mut treeset: HashSet<Coord> = HashSet::new();
    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                let y = y as isize;
                let x = x as isize;
                treeset.insert(Coord { y, x });
                tree.push(Coord { y, x });
            }
        }
    }
    (tree, treeset)
}

fn check_square(tl: &Coord, tr: &Coord, treeset: &HashSet<Coord>) -> bool {
    let dy = tr.y - tl.y;
    let dx = tr.x - tl.x;

    let bl = Coord {
        y: tl.y + dx,
        x: tl.x - dy,
    };
    let br = Coord {
        y: tr.y + dx,
        x: tr.x - dy,
    };
    let res = treeset.contains(&bl) && treeset.contains(&br);
    // if res {
    //     eprintln!("{}({:?},{:?},{:?},{:?})", side, tl, tr, bl, br);
    // }
    res
}

fn solution(input: &str) -> String {
    let mut result = 0;
    let (trees, treeset) = collect_trees(input);

    for t in &trees {
        let candidates: Vec<&Coord> = trees.iter().filter(|o| o.y >= t.y && o.x > t.x).collect();
        result += candidates
            .iter()
            .map(|other| {
                if check_square(t, other, &treeset) {
                    1
                } else {
                    0
                }
            })
            .sum::<i32>();
    }

    result.to_string()
}

fn main() {
    let input = aoc2026::read_input(env!("CARGO_MANIFEST_DIR"));
    let answer = solution(&input);

    println!("Answer: {}", answer);
}

#[cfg(test)]
mod main_tests;
