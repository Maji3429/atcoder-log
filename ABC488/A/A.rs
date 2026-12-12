// https://atcoder.jp/contests/abc488/tasks/abc488_a
// https://github.com/Maji3429/atcoder-log

use std::io::{self, Read};

fn main() {
  let mut std = String::new();
  io::stdin().read_to_string(&mut std).unwrap();
  let mut input = std.split_whitespace();
  
  let a: Vec<char> = input.next().unwrap().chars().collect();
  let b: Vec<char> = input.next().unwrap().chars().collect();
  let c: Vec<char> = input.next().unwrap().chars().collect();
  if  a[0]==c[0] || a[1]==c[0] {
      if b[0]==c[1] || b[1]==c[1] {
          println!("Yes");
      } else {
          println!("No");
      }
  } else {
      println!("No");
  }
}
