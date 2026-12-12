// https://atcoder.jp/contests/abc488/tasks/abc488_c
// https://github.com/Maji3429/atcoder-log
use std::io::{self, Read};

/* 
 * ポイント1＝操作によって何が変わり、何が変わらないかを調べること
 * ポイント2＝最終形を想像し、逆算して考えること
 * 
 * この問題は0と1の数は最初も最後も等しい。交換するだけだから。
 * つまり、10010011という配列に対する、最終的な入れ替え後の形は以下しかあり得ない
 *    [11110000], [01111000], [00111100], [00011110], [00001111]
 * 完成状態の1の位置は必ず4マスの連続した範囲になる
 * この4マスの連続した、想定解区間について、元の配列のうちこの区間に入っている「1」は移動する必要がない
 * したがって、この区間の長さをMとすると、移動が必要な回数は
 *  M - 区間内の1の個数
 * となる
 */

fn main() {
    let mut std = String::new();
    io::stdin().read_to_string(&mut std).unwrap();
    let mut input = std.split_whitespace();
    let n: usize = input.next().unwrap().parse().unwrap();
    let s: String = input.next().unwrap().to_string();

    let s: &[u8] = s.as_bytes(); // String をバイト列 (&[u8]) に変換。
    // b'0' == 48
    // b'1' == 49

    let mut prefix = vec![0usize;n+1]; // 0usize = 0 as usize

    for i in 0..n {

        // (s[i] == b'1') as usize ：等式をusizeキャスト。配列の番目が1なら1を、0なら0を足す。(s[i] - b'0') as usize としても求められる
        prefix[i + 1] = prefix[i] + (s[i] == b'1') as usize; // b'hoge' で、hogeの2進数が求められる

        // prefix[i] == 先頭から i 文字分に含まれる 1 の個数
        // この数え方は前回までにやっている。つまり、その配列がそこまで同一かどうかを数え上げるために、累積和を使うことで、そのidxに置かれた累積和の値はその連続したかたまりの先頭idxを指し示すという手法
    }

    let m = prefix[n];  // 想定解区間の長さ

    let ans = (m..=n)
        .map(|i| m-(prefix[i] - prefix[i - m]))  // 長さ m の区間に含まれる 1 の個数
        .min()
        .unwrap();

    println!("{ans}");
    
}
