use std::collections::HashMap;

#[derive(Clone)]
struct Pos {
    x: u64,
    y: u64,
}

fn main() {
    let input = include_str!("../../input_example.txt").trim();

    let reds: Vec<Pos> = input
        .split("\n")
        .map(|p| {
            let (x, y) = p.split_once(",").unwrap();
            let x: u64 = x.parse().unwrap();
            let y: u64 = y.parse().unwrap();
            Pos { x, y }
        })
        .collect();
}
