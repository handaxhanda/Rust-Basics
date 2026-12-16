use rand::Rng;
use std::io;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    println!("The secret number is:{secret_number}");

    println!("Please input your guess.");

    let mut guess = String::new(); //String型の関連関数newの意味
    //string型はUTF-8エンコードされたテキスト片。

    io::stdin() //ターミナルの標準入力へのハンドルを返す型std::io::Stdinのインスタンスを返す
        .read_line(&mut guess) //参照渡しデフォルトはイミュータブル(不変)　関数の戻り値はResultという列挙型のenum
        //Result型にもメソッドがあり、expect関数はResultの値がOKだったらユーザ入力のバイト数、Errだったら引数のメッセージを表示する。
        .expect("Failed to read line");

    println!("You guessed: {guess}");
}
