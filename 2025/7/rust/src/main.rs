use std::{
    char,
    collections::{HashMap, HashSet},
};

fn main() {
    let input = include_str!("../../input_example.txt").trim();

    let mut input: Vec<&str> = input.trim().split("\n").collect();
    let start = input[0].find("S").unwrap() as u32;
    let splitters_map: Vec<HashSet<u32>> = input[0..input.len()]
        .iter()
        .enumerate()
        .map(|(i, line)| if i % 2 != 0 { "" } else { line })
        .filter(|line| line != &"")
        .map(|line| {
            line.chars()
                .enumerate()
                .fold(HashSet::new(), |mut s, (i, char)| {
                    if char == '^' {
                        s.insert(i as u32);
                    }
                    s
                })
        })
        .collect();

    let timelines = {
        let mut timelines: HashMap<String, u32> = HashMap::new();
        timelines.insert("".to_string(), start);
        for splitters in splitters_map {
            for (timeline, pos) in timelines.clone() {
                if splitters.contains(&pos) {
                    timelines.remove(&timeline);
                    timelines.insert(format!("{timeline}+"), pos + 1);
                    timelines.insert(format!("{timeline}-"), pos - 1);
                }
            }
        }
        timelines
    };
    println!("{}", timelines.len());
}
