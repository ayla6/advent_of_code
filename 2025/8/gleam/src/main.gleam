import gleam/dict
import gleam/float
import gleam/int
import gleam/io
import gleam/list
import gleam/result
import gleam/set
import gleam/string
import simplifile as file

pub type Pos {
  Pos(x: Int, y: Int, z: Int)
}

pub fn get_distance(p: Pos, q: Pos) {
  let assert Ok(x) = int.power(p.x - q.x, 2.0)
  let assert Ok(y) = int.power(p.y - q.y, 2.0)
  let assert Ok(z) = int.power(p.z - q.z, 2.0)
  float.square_root(x +. y +. z) |> result.unwrap(0.0)
}

pub fn find_closest(p: Pos, l: set.Set(Pos)) {
  l
  |> set.fold(Pos(100_000_000, 100_000_000, 100_000_000), fn(l, q) {
    case get_distance(p, q) <. get_distance(p, l) {
      True -> q
      False -> l
    }
  })
}

pub fn main() {
  let assert Ok(input) = file.read(from: "../input.txt")
    as "Input file not found"
  let boxes =
    input
    |> string.trim
    |> string.split("\n")
    |> list.map(fn(pos) {
      let assert [x, y, z] = pos |> string.split(",")
      let assert Ok(x) = int.parse(x)
      let assert Ok(y) = int.parse(y)
      let assert Ok(z) = int.parse(z)
      Pos(x, y, z)
    })
  let box_set = set.from_list(boxes)
  let connections = boxes |> list.map()
  let result =
    boxes
    |> list.fold(set.new(), fn(circuits, box) {
      let circuit_list = circuits |> set.to_list

      let old_circuit =
        circuit_list
        |> list.find(fn(circuit) { set.contains(circuit, box) })
        |> result.unwrap(set.new() |> set.insert(box))

      let closest = find_closest(box, box_set |> set.delete(box))

      let closest_circuit =
        circuit_list
        |> list.find(fn(circuit) { set.contains(circuit, closest) })
        |> result.unwrap(set.new() |> set.insert(closest))

      let circuit =
        old_circuit
        |> set.fold(closest_circuit, fn(circuit, box) {
          circuit |> set.insert(box)
        })

      circuits
      |> set.delete(old_circuit)
      |> set.delete(closest_circuit)
      |> set.insert(circuit)
    })
  // echo result
  result
  |> set.each(fn(a) { echo a |> set.to_list })
  let result =
    result
    |> set.to_list
    |> list.map(fn(s) { set.size(s) })
    |> list.sort(int.compare)
    |> list.reverse
  echo result
  let result =
    result
    |> list.take(3)
    |> list.fold(1, int.multiply)
  echo result
}
