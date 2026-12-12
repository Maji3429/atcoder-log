// https://atcoder.jp/contests/abc488/tasks/abc488_c
// https://github.com/Maji3429/atcoder-log
use std::io::{self, Read};

fn verify_count(s: Vec<char>) -> (bool, usize) {
    let mut values: Vec<(usize, usize)> = Vec::new(); // (position, length)
    let mut counter = 0;
    let mut before = false;
    for (idx, i) in s.into_iter().enumerate() {
        // dbg!(&idx, &i);
        if i=='1' {
            counter += 1;
            before = true;
        } else {
            if before {
                values.push((idx-1, counter));
            }
            counter = 0;
            before = false;
        }
    }
    if values.len()==2 { return (true, 2) };
    if values.len()==3 { return (true, 3) };
    (false, values.len())
}

// 各「0」のランクを作成する。返り値はランク順の「0」のidx。
fn make_rank(s: Vec<char>, n:usize) -> Vec<isize> {
    let mut ans: Vec<isize> = vec![0;n];
    for (idx, i) in s.into_iter().enumerate() {
        if i=='0' {continue};
        for j in 0..n {
            ans[j] += (n as isize-(j as isize -idx as isize).abs());
        }
    }
    ans
}

fn main() {
    let mut std = String::new();
    io::stdin().read_to_string(&mut std).unwrap();
    let mut input = std.split_whitespace();
    let n: usize = input.next().unwrap().parse().unwrap();
    let s: Vec<char> = input.next().unwrap().chars().collect();

    
    // まとまりで考えるのが良さそう
    // 0・1配列の中で、1が一番まとまっているところを中心に考える。なお、この最もまとまっている場所は複数候補があるが、それぞれ試して最も少ない手数で終えたものを正解とする
    // 複数箇所を挙げるため、solve関数で見やすく行う
    // まとまりの脇にある0を最も「＋の磁力が強い」とし、まとまりから最も遠い1を「最もーの磁力が強い」として、外側にある1を内側にある0に埋めていくイメージでやる
    // なぜ記号でなくて数字なのかは不明

    // 最も1がまとまってる位置の右端の1の位置とそのまとまりの長さを求める
    let initial_value = verify_count(s.clone());
    dbg!(&initial_value.1);
    let initial_rank = make_rank(s.clone(), n);
    dbg!(&initial_rank);
    // この中で最も大きいまとまりの候補を探し、・・・？
}
