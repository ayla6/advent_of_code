import gleam/int
import gleam/io
import gleam/list
import gleam/string
import simplifile as file

type Pos {
  Pos(x: Int, y: Int)
}

fn area(p1: Pos, p2: Pos) {
  int.absolute_value({ p1.x - p2.x + 1 } * { p1.y - p2.y + 1 })
}

pub fn main() {
  let assert Ok(input) = file.read(from: "../input.txt")
    as "Input file not found"
  let reds =
    input
    |> string.trim
    |> string.split("\n")
    |> list.map(fn(p) {
      let assert [x, y] = string.split(p, ",")
      let assert Ok(x) = int.parse(x)
      let assert Ok(y) = int.parse(y)
      Pos(x, y)
    })

  let highest =
    reds
    |> list.fold(0, fn(h, p1) {
      reds
      |> list.fold(h, fn(h, p2) {
        let a = area(p1, p2)
        case a > h {
          True -> a
          False -> h
        }
      })
    })

  echo highest
}
