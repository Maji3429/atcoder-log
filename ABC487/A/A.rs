// https://atcoder.jp/contests/abc487/tasks/abc487_a
// https://github.com/Maji3429/atcoder-log

use std::io::{self, Read};

fn main() {
  let mut std = String::new();
  io::stdin().read_to_string(&mut std).unwrap();
  let mut input = std.split_whitespace();
  
  let a: f32 = input.next().unwrap().parse().unwrap();
  let b: f32 = input.next().unwrap().parse().unwrap();
  if a*2.54 > b {
      println!("A");
  } else {
      println!("B");
  }
}
