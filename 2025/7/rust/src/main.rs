use std::{
    char,
    collections::{HashMap, HashSet},
    mem::swap,
};

fn main() {
    let input = include_str!("../../input.txt").trim();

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
        let mut timelines_new: HashMap<String, u32> = HashMap::new();
        for (i, splitters) in splitters_map.iter().enumerate() {
            println!("at: {}", i);
            for (timeline, pos) in &timelines {
                if splitters.contains(&pos) {
                    timelines_new.insert(format!("{timeline}+"), pos + 1);
                    timelines_new.insert(format!("{timeline}-"), pos - 1);
                } else {
                    timelines_new.insert(format!("{timeline}|"), *pos);
                }
            }
            swap(&mut timelines, &mut timelines_new);
            timelines_new.clear();
        }
        timelines
    };
    println!("{}", timelines.len());
}
