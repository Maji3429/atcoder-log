// https://atcoder.jp/contests/abc487/tasks/abc487_b
// https://github.com/Maji3429/atcoder-log
/* 
 * - sum は宣言後に一度も参照されていません。minus は mut が付いていますが常に 1.0 のまま変化しません。
 * - 式 (b * (100.0/(2.0*a)))/100.0 は数学的には b / (2.0 * a) と同じ値
 * - if a > b の分岐で 1 を出力していますが、直後の else if 内のループも1回目の反復で条件を満たして 1 を出力するため、役割が重なっています
 * - counter を 1 で初期化して最後に counter - 1 を出力しています。
 * - dbg! が残っています。また、入力文字列の変数名 std は標準ライブラリと名前が衝突するため、buf などに変えるほうが安全です
 */
use std::io::{self, Read};

fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let mut input = buf.split_whitespace();

    let a: u128 = input.next().unwrap().parse().unwrap();
    let b: u128 = input.next().unwrap().parse().unwrap();

    if 2 * a <= b {
        println!("-1");
        return;
    }
    
    // $k$ 回目までの和 $S_k$ は、上限の $2a$ から残り分を引いた形で表せる
    // $$S_k = 2a - \frac{2a}{2^k}$$
    // この和が $b$ 以上になる条件は、$$2a - \frac{2a}{2^k} \ge b$$
    // 割り算はよくないので、それを消す目的で、まず分数だけ右辺に移します
    // 両辺を2^kします
    // $$2^k (2a - b) \ge 2a$$ が成り立つ最小のkが答え
    let target = 2 * a;
    let mut diff = 2 * a - b;
    let mut count = 0;
    while diff < target {  // 無理にloop式を使う理由はなかった
        diff *= 2; // 2^kを進めている
        count += 1;
    }
    println!("{}", count);
}