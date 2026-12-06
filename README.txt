Rust-Basics 学習メモ

参照サイト：The Rust Programming Language 日本語版
https://doc.rust-jp.rs/book-ja/title-page.html

新しい学習用プロジェクトを作る（PowerShell）

リポジトリのルートで実行する。フォルダ名 day_3 とパッケージ名 day3 は学習回に合わせて変更する。フォルダがすでにあれば mkdir は省略する。

    mkdir day_3
    cd day_3
    cargo init --bin --name day3 --vcs none

これで Cargo.toml（パッケージ設定）と src/main.rs（実行の起点）ができる。
--vcs none を指定すると、親の Git リポジトリでそのまま管理できる。

src/main.rs を編集したら、同じフォルダで実行する。

    cargo check  # コンパイルエラーがないか確認する
    cargo run    # ビルドして実行する
