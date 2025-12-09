#[derive(Clone, Debug, PartialEq)]
struct Pos {
    x: i64,
    y: i64,
    z: i64,
}

fn get_distance(p: &Pos, q: &Pos) -> f64 {
    (((p.x - q.x).pow(2) + (p.y - q.y).pow(2) + (p.z - q.z).pow(2)) as f64)
        .sqrt()
}

fn get_closest(p: &Pos, l: &Vec<Pos>) -> Pos {
    l.iter()
        .reduce(|l, q| {
            if l == p || (p != q && get_distance(p, q) < get_distance(p, l)) {
                q
            } else {
                l
            }
        })
        .unwrap()
        .clone()
}

fn main() {
    let boxes: Vec<Pos> = include_str!("../../input_example.txt")
        .trim()
        .split("\n")
        .map(|p| {
            let [x, y, z] = p
                .splitn(3, ',')
                .map(|i| i.parse::<i64>().unwrap())
                .collect::<Vec<i64>>()[..]
            else {
                panic!("damn!")
            };
            Pos { x, y, z }
        })
        .collect();

    let mut circuits: Vec<Vec<&Pos>> = boxes.iter().map(|b| vec![b]).collect();
    for p in boxes.iter() {
        let closest = get_closest(&p, &boxes);
        let circuits_clone = circuits.clone();

        let closest_circuit = circuits_clone
            .iter()
            .find(|c| c.contains(&&closest))
            .unwrap();

        if closest_circuit.contains(&&p) {
            continue;
        }

        let current_circuit =
            circuits_clone.iter().find(|c| c.contains(&&p)).unwrap();

        let mut nc = current_circuit.clone();
        nc.extend(closest_circuit);

        circuits.retain(|v| v != closest_circuit && v != current_circuit);

        circuits.push(nc);
    }
    circuits.sort_by(|a, b| a.len().cmp(&b.len()));
    circuits.reverse();
    println!("{:?}", circuits);
    let res = circuits.iter().take(3).fold(1, |acc, l| acc * l.len());
    println!("{res}");
}
