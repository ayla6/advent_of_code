import gleam/int
import gleam/io
import gleam/list
import gleam/result
import gleam/string
import simplifile as file

pub type Direction {
  Right
  Left
}

pub fn main() {
  let assert Ok(input) = file.read(from: "../input.txt")
    as "Input file not found"
  let input =
    input
    |> string.trim
    |> string.split(", ")
    |> list.map(fn(i) {
      let dir = string.first(i) |> result.unwrap("R")
      let dir = case dir {
        "R" -> Right
        "L" | _ -> Left
      }

      let amount = string.drop_start(i, 1) |> int.parse |> result.unwrap(0)

      #(dir, amount)
    })

  5
  |> int.to_string
  |> io.println
}
