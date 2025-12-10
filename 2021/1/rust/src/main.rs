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
}
