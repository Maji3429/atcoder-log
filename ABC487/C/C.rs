// https://atcoder.jp/contests/abc487/tasks/abc487_c
// https://github.com/Maji3429/atcoder-log
use std::io::{self, Read};

fn main() {
    let mut std = String::new();
    io::stdin().read_to_string(&mut std).unwrap();
    let mut input = std.split_whitespace();
    let n: usize = input.next().unwrap().parse().unwrap();

    let mut a_ij: Vec<Vec<(usize, bool)>> = (0..n)
        .map(|(_, _)| {
            (0..n).map(|(_, _)| {
                (
                    input.next().unwrap().parse::<usize>().unwrap().collect(),
                    true,
                )
            }) // trueは食べられマス
        })
        .collect();

    dbg!(&a_ij);

    let mut ans: usize = 1;
    let mut counter: usize = 0;
    let mut hard_history: Vec<usize> = Vec::new();
    let mut now: (usize, usize) = (0, 0);
    let mut flag: bool = true;
    loop {
        ans += 1;

        let mut candicate: Vec<(isize, isize)> = Vec::new();
        candicate.push((now.0, now.1 + 1)); // right
        candicate.push((now.0 - 1, now.1)); // down
        candicate.push((now.0 + 1, now.1)); // up
        candicate.push((now.0, now.1 - 1)); // left
        for (i, j) in candicate {
            if ans % 2 == 0 && a_ij[i][j].0 < hard_history {
                a_ij[i][j].1 == false;
                flag = false;
                break;
            } else if ans % 2 == 1 && a_ij[i][j].0 > hard_history {
                a_ij[i][j].1 == false;
                flag = false;
                break;
            } else {
                continue;
            }
        }
        if flag {
            break;
        }
    }
    if flag {
        println!("-1");
    } else {
        println!("{}", ans);
    }
}
