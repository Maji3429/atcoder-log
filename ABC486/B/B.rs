// https://atcoder.jp/contests/abc486/tasks/abc486_b
// https://github.com/Maji3429/atcoder-log

use std::io::{self, Read};

fn main() {
  let mut std = String::new();
  io::stdin().read_to_string(&mut std).unwrap();
  let mut input = std.split_whitespace();
  
  let n: usize = input.next().unwrap().parse().unwrap();
  let m: usize = input.next().unwrap().parse().unwrap();
  let mut a_n: Vec<bool> = vec![false;101];

  for _ in 0..n {
      let num: usize = input.next().unwrap().parse().unwrap();
      a_n[num] = true;
  }

  for _ in 0..m {
      let x: usize = input.next().unwrap().parse().unwrap();
      let y: usize = input.next().unwrap().parse().unwrap();
      a_n[x] = false;
      a_n[y] = true;
  }

  for (idx, i) in a_n.into_iter().enumerate() {
      if i==true {
          println!("{}", idx);
      }
  }
}
