// https://atcoder.jp/contests/abc486/tasks/abc486_a
// https://github.com/Maji3429/atcoder-log

use std::io::{self, Read};

fn main() {
  let mut std = String::new();
  io::stdin().read_to_string(&mut std).unwrap();
  let mut input = std.split_whitespace();
  
  let _n: usize = input.next().unwrap().parse().unwrap();
  let s: Vec<char> = input.next().unwrap().chars().collect();
  for i in s {
      if i=='A' {
          println!("Alpha");
      } else if i=='B' {
          println!("Bravo");
      } else {
          println!("Charlie");
      }
  }
}
