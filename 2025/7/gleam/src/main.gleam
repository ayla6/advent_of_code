import gleam/dict
import gleam/int
import gleam/io
import gleam/list
import gleam/result
import gleam/set
import gleam/string
import simplifile as file

pub fn main() {
  let assert Ok(input) = file.read(from: "../input.txt")
    as "Input file not found"
  let input = input |> string.trim |> string.split("\n")
  let assert Ok(start) = input |> list.first
  let start =
    start
    |> string.to_graphemes
    |> list.index_fold(0, fn(acc, v, i) {
      case v {
        "S" -> i
        _ -> acc
      }
    })
  let splitters =
    input
    |> list.drop(1)
    |> list.index_map(fn(line, i) {
      case i % 2 {
        0 -> ""
        _ -> line
      }
    })
    |> list.filter(fn(line) { line != "" })
    |> list.map(fn(line) {
      line
      |> string.to_graphemes
      |> list.index_fold(set.new(), fn(d, char, i) {
        case char {
          "^" -> set.insert(d, i)
          _ -> d
        }
      })
    })
  let #(beams, times) =
    echo splitters
      |> list.fold(#(set.new() |> set.insert(start), 0), fn(acc, splitters) {
        let #(beams, times) = acc
        beams
        |> set.fold(#(beams, times), fn(acc, beam) {
          let #(beams, times) = acc
          case splitters |> set.contains(beam) {
            False -> acc
            True -> {
              #(
                beams
                  |> set.delete(beam)
                  |> set.insert(beam - 1)
                  |> set.insert(beam + 1),
                times + 1,
              )
            }
          }
        })
      })
  echo set.size(beams)
}
