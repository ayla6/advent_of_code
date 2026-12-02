use std::collections::{HashMap, HashSet};

fn main() {
    let (input, reverse) = {
        let mut d: HashMap<&str, Vec<&str>> = HashMap::new();
        let mut r: HashMap<&str, HashSet<&str>> = HashMap::new();
        include_str!("../../input_example.txt")
            .trim()
            .split("\n")
            .map(|l| {
                let (device, outputs) = l.split_once(":").unwrap();
                let outputs: Vec<&str> = outputs.trim().split(" ").collect();
                (device, outputs)
            })
            .for_each(|(device, outputs)| {
                outputs.iter().for_each(|output| {
                    r.entry(output).or_default().insert(device);
                });
                d.insert(device, outputs);
            });
        (d, r)
    };

    println!("{:?}", input);
    println!("{:?}", reverse);
}
