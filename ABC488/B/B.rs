// https://atcoder.jp/contests/abc488/tasks/abc488_b
// https://github.com/Maji3429/atcoder-log
use std::collections::HashSet;
use std::io::{self, Read, Write, BufWriter};

fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let mut input = buf.split_whitespace();
    let mut out = BufWriter::new(io::stdout().lock());

    let s: Vec<char> = input.next().unwrap().chars().collect();

    // 重複を吸収する配列は、Rustにおいては、HashSetにinsertを使う。これ自体はt/fを返す
    let mut s_hashset = HashSet::new();
    for i in s {
        s_hashset.insert(i);
    }
    for i in s_hashset {
        write!(out, "{}", i).unwrap();
    }
}
