// https://atcoder.jp/contests/abc486/tasks/abc486_c
// https://github.com/Maji3429/atcoder-log
/* 
 * 1. メモリ確保の削減（バイトスライス &[u8] の直接利用）
 *  現在のコードでは、入力文字列 s から新しいベクタ Vec<bool> をヒープ上に確保しています。
 *  今回の入力は ASCII 文字（o と .）のみであるため、as_bytes() を使って
 *  元の文字列のメモリ領域をそのまま &[u8] として参照すれば、追加のメモリ確保をゼロにできます。
 * 2. Rustらしい記述への改善点
 *  真偽値の比較: if s == 'o' { true } else { false } や s_char[i] == false は、
 *  それぞれ s == 'o' と !s_char[i] に簡略化できます。
 *  添字アクセスの回避（イテレータの活用）: 0..s_char.len() で添字アクセスすると、毎回配列の境界チェックが発生します。
 *  前半 s[..k] と、後半 s[k..] を zip で並べて走査すると、境界チェックが消えて安全性と可読性が高まります。 
 */
use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut iter = input.split_whitespace();

    let _n: usize = iter.next().unwrap().parse().unwrap();
    let k: usize = iter.next().unwrap().parse().unwrap();
    let s = iter.next().unwrap().as_bytes();
    // # as_bytes()
    // 文字列（str や String）を UTF-8のバイトスライス（&[u8]）として参照するメソッド
    // 所有権を移動せず、コピーも発生しないゼロコスト変換
    // ex) [a, b, c] -> &[97, 98, 99]

    // 1. 先頭 k 個のうち 'o' であるものの数
    let head = s[..k].iter().filter(|&&b| b == b'o').count();

    // 2. k 番目以降について、自身が 'o' かつ k 個手前が 'o' でないものの数
    let tail = s[k..]
        .iter()
        .zip(s.iter())  // zip() 2つのイテレータを1つにまとめ、要素のペア（タプル）を順に生成するメソッド
        .filter(|&(&curr, &prev)| curr == b'o' && prev != b'o')
        .count();

    println!("{}", head + tail);
}