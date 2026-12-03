// https://atcoder.jp/contests/abc486/tasks/abc486_c
// https://github.com/Maji3429/atcoder-log
use std::io::{self, Read, Write, BufWriter};

fn main() {
    let mut std = String::new();
    io::stdin().read_to_string(&mut std).unwrap();
    let mut input = std.split_whitespace();
    let mut out = BufWriter::new(io::stdout().lock());
    let _n: usize = input.next().unwrap().parse().unwrap();
    let k: usize = input.next().unwrap().parse().unwrap();
    
    let s_char: Vec<bool> = input.next().unwrap()
        .chars()
        .map(|s| {
            if s=='o' { true } else { false }
        })
        .collect();

    let mut ans: usize = 0;
  
    // 灯っているランプから見て、
    // K個左にランプが存在しないか、
    // あるいは、 K個左のランプが消灯している
    // 場合に、このランプ自体を選択する必要性が出てくる。と、整理できるかどうか...。
    for i in 0..s_char.len() {
        if s_char[i]==false {continue;}
        if i < k {
            ans += 1;
        } else if s_char[i-k] == false {
            ans += 1;
        }
    }
    writeln!(out, "{}", ans).unwrap();
}
