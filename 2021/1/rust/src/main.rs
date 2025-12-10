const WINDOW_SIZE: usize = 3;
const WINDOW_SIZE_M1: usize = WINDOW_SIZE - 1;

fn main() {
    let input = include_str!("../../input.txt")
        .trim()
        .split("\n")
        .map(|n| n.parse().unwrap())
        .collect::<Vec<u64>>();

    let (result, _last) = input.iter().enumerate().fold(
        (0u64, 0u64),
        |(result, last), (i, height)| match (i, height > &last) {
            (0, _) | (_, false) => (result, *height),
            _ => (result + 1, *height),
        },
    );

    println!("Part 1: {result}");

    // had some minor off by one errors here lol im dumb
    let mut result = 0;
    for i in 1..input.len() - WINDOW_SIZE_M1 {
        let cur = input[i..i + 3].iter().sum::<u64>();
        // yeah im recalculating that
        let last = input[i - 1..i + 2].iter().sum::<u64>();
        if cur > last {
            result += 1;
        }
    }
    println!("Part 2: {result}");
}
