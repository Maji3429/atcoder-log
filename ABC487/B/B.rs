// https://atcoder.jp/contests/abc487/tasks/abc487_b
// https://github.com/Maji3429/atcoder-log

use std::io::{self, Read};

fn main() {
    let mut std = String::new();
    io::stdin().read_to_string(&mut std).unwrap();
    let mut input = std.split_whitespace();

    let a: f64 = input.next().unwrap().parse().unwrap();
    let b: f64 = input.next().unwrap().parse().unwrap();

    // 無限等比級数の和の公式から、(1/2)^nのnが1から無限大=1になる。ここにn=0の場合を加えればいいので、
    // 1+1=2
    // つまり、2a>bを判定すれば良い...
    // その上で計算する際は、面積2aの正方形を考え、百分率で正規化する。
    // 15 26の例では、
    // 26/30 -> 57.69/100
    // この割合を、0.5, 0.75, 0.875...が超えられるかということは、逆に言えば、
    // 0.5769 -(0.5) > 0
    // 0.0769 -0.25 < 0 →ここが終点
    // このようにして、計算の重い割り算を極力避けつつ速めに計算を終えることができる
    if a > b {
        println!("1");
    } else if 2.0 * a > b {
        // ちゃんと超えられるとわかってから初めて計算する
        let mut counter: usize = 1;
        let minus: f64 = 1.0;
        let mut division: f64 = 1.0;
        let mut c: f64 = (b * (100.0 / (2.0 * a))) / 100.0;
        dbg!(&c);
        loop {
            counter += 1;
            division *= 2.0;
            c -= minus / division;
            dbg!(&c, minus / division);
            if c <= 0.0 {
                break;
            }
        }
        println!("{}", counter - 1);
    } else {
        println!("-1");
    }
}
