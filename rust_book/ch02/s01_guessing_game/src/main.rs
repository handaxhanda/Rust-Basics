use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guess the number!");

    //let secret_number = rand::thread_rng().gen_range(1..=100);//randクレートが0.9.0にアップデートされたときに関数名が変更された
    let secret_number = rand::rng().random_range(1..=100);

    println!("The secret number is:{secret_number}");

    println!("Please input your guess.");

    let mut guess = String::new(); //String型の関連関数newの意味
    //string型はUTF-8エンコードされたテキスト片。

    io::stdin() //ターミナルの標準入力へのハンドルを返す型std::io::Stdinのインスタンスを返す
        .read_line(&mut guess) //参照渡しデフォルトはイミュータブル(不変)　関数の戻り値はResultという列挙型のenum
        //Result型にもメソッドがあり、expect関数はResultの値がOKだったらユーザ入力のバイト数、Errだったら引数のメッセージを表示する。
        .expect("Failed to read line");

    //シャドーイング、新しい値で覆い隠す。変数guessを再利用する。型変換でよく使われる手法
    // trim関数は空白を除去する。
    let guess: u32 = guess.trim().parse().expect("Please type a number!"); //変換失敗時は数値を入力してと出力する

    println!("You guessed: {guess}");

    match guess.cmp(&secret_number) {
        //guessとsecret_numberを比較していることからsecret_numberもu32型であるべきと型推論する
        Ordering::Less => println!("Too small!"),
        Ordering::Greater => println!("Too big!"),
        Ordering::Equal => println!("You win!"),
    }
}
