# Rust Seminar for C Programmers

Copyright (c) Naohiko Shimizu <nshimizu@ip-arch.jp>, 2026. All rights reserved.

C言語プログラマを対象としたRust言語の演習教材です。

C言語の基本を学んだことのある人を対象に、C言語との違いを意識しながら、Rustの基本文法から実践的なプログラミングまで段階的に学びます。

## 使い方

授業ノート（PDF）は [`lectures/`](lectures/) に、サンプルコードは `chap*` などのフォルダーに格納しています。各章と教材の対応については、以下のレッスン一覧を参照してください。


1. 第1部のノートを参考に、Rust、Cargo、Visual Studio Codeなど、必要なソフトウェアをインストールしてください。
   C言語との比較に使用するプログラムを実行する場合は、Visual StudioのC/C++開発環境も必要です。
2. Visual Studio Codeを起動し、「フォルダーを開く」から、このリポジトリのフォルダーを開きます。
3. Explorerから、実行したいサンプルプログラムの `src/main.rs` を開きます。
4. F5キーを押して、ビルドと実行を確認します。

ターミナルから実行する場合は、対象のCargoプロジェクトのフォルダーに移動し、次のコマンドを実行してください。

```console
cargo run
```

## レッスン一覧

「授業ノート」は [`lectures/`](lectures/) に格納されているPDF、「サンプル」は各レッスンのサンプルコードのフォルダーです。

### 第1部：概要と開発環境導入

| 章 | 内容 | 授業ノート | サンプル |
|---:|---|---|---|
| 1 | Rustとは何か | [PDF](<lectures/chap1/第１章：Rustとは何か.pdf>) | [コード](chap1/) |
| 2 | Rustをインストールしよう | [PDF](<lectures/chap1/第２章：Rustをインストールしよう.pdf>) | - |
| 3 | Cargoパッケージの作成 | [PDF](<lectures/chap1/第３章：Cargoパッケージの作成.pdf>) | - |
| 4 | VS Codeでの開発 | [PDF](<lectures/chap1/第４章：VS-Codeでの開発.pdf>) | - |
| 5 | Rustプログラムの構造 | [PDF](<lectures/chap1/第５章：Rustプログラムの構造.pdf>) | [コード](chap1/) |

### 第2部：Rustの基本文法

| 章 | 内容 | 授業ノート | サンプル |
|---:|---|---|---|
| 6 | 変数を使おう（let、mut、定数） | [PDF](<lectures/chap2/第6章：変数を使おう（let、mut、定数）.pdf>) | [コード](chap2/section6/) |
| 7 | データ型を覚えよう（整数、浮動小数点、bool、char） | [PDF](<lectures/chap2/第7章：データ型を覚えよう（整数、浮動小数点、bool、char）.pdf>) | [コード](chap2/section7/) |
| 8 | 演算子を使おう（算術、比較、論理、ビット演算） | [PDF](<lectures/chap2/第8章：演算子を使おう（算術、比較、論理、ビット演算）.pdf>) | [コード](chap2/section8/) |
| 9 | 文字列を扱おう（String、&str） | [PDF](<lectures/chap2/第9章：文字列を扱おう（String、&str）.pdf>) | [コード](chap2/section9/) |
| 10 | 標準入力からデータを読み込もう | [PDF](<lectures/chap2/第10章：標準入力からデータを読み込もう.pdf>) | [コード](chap2/section10/) |
| 11 | 条件分岐を使おう（if、else、match） | [PDF](<lectures/chap2/第11章：条件分岐を使おう（if、else、match）.pdf>) | [コード](chap2/section11/) |
| 12 | 繰り返し処理を使おう（loop、while、for） | [PDF](<lectures/chap2/第12章：繰り返し処理を使おう（loop、while、for）.pdf>) | [コード](chap2/section12/) |
| 13 | 配列とタプル（配列、タプル、スライス） | [PDF](<lectures/chap2/第13章：配列とタプル（配列、タプル、スライス）.pdf>) | [コード](chap2/section13/) |
| 14 | 関数を作ろう（fn、引数、戻り値） | [PDF](<lectures/chap2/第14章：関数を作ろう（fn、引数、戻り値）.pdf>) | [コード](chap2/section14/) |


### 第3部：スコープとデータ構造

| 章 | 内容 | 授業ノート | サンプル |
|---:|---|---|---|
| 15 | スコープを理解しよう | [PDF](<lectures/chap3/第１５章：スコープを理解しよう（変数の有効範囲）.pdf>) | [コード](chap3/section15/) |
| 16 | 構造体を使おう（struct）| [PDF](<lectures/chap3/第１６章　構造体を使おう（struct）.pdf>) | [コード](chap3/section16/) |
| 17 | 列挙型を使おう | [PDF](<lectures/chap3/第１７章　列挙型を使おう（enum）.pdf>) | [コード](chap3/section17/) |
| 18 | Option型を理解しよう（Some、None）| [PDF](<lectures/chap3/第１８章：Option型を理解しよう（Some、None）.pdf>) | [コード](chap3/section18/) |
| 19 | Result型を理解しよう（成功と失敗を扱う）| [PDF](<lectures/chap3/第１９章：Result型を理解しよう（成功と失敗を扱う）.pdf>) | [コード](chap3/section19/) |
| 20 | Vecを使おう（可変長配列） | [PDF](<lectures/chap3/第２０章　Vecを使おう（可変長配列）.pdf>) | [コード](chap3/section20/) |
| 21 | HashMapを使おう（キーと値によるデータ管理）| [PDF](<lectures/chap3/第２１章　HashMapを使おう（キーと値によるデータ管理）.pdf>) | [コード](chap3/section21/) |

### 第4部：所有権

| 章 | 内容 | 授業ノート | サンプル |
|---:|---|---|---|
| 22 | 所有権とは何か （Rustのメモリ管理）| [PDF](<lectures/chap4/第２２章　所有権とは何か（Rustのメモリ管理）.pdf>) | [コード](chap4/section22/) |
| 23 | ムーブを理解しよう  所有権の移動 | [PDF](<lectures/chap4/第２３章　ムーブを理解しよう（所有権の移動）.pdf>) | [コード](chap4/section23/) |
| 24 | CloneとCopy（値の複製） | [PDF](<lectures/chap4/第２４章　CloneとCopy（値の複製）.pdf>) | [コード](chap4/section24/) |
| 25 | 参照を理解しよう   &による参照 | [PDF](<lectures/chap4/第２５章　参照を理解しよう（＆による参照）.pdf>) | [コード](chap4/section25/) |
| 26 | 可変参照を使おう   &mut | [PDF](<lectures/chap4/第２６章　可変参照を使おう（&mut）.pdf>) | [コード](chap4/section26/) |
| 27 | 借用のルール   不変参照と可変参照 | [PDF](<lectures/chap4/第２７章　借用のルールを理解しよう（借用チェッカー）.pdf>) | [コード](chap4/section27/) |
| 28 | スライスを使おう   文字列スライス、配列スライス | [PDF](<lectures/chap4/第２８章　スライスを使おう（文字列スライス、配列スライス）.pdf>) | [コード](chap4/section28/) |
| 29 | ライフタイムとは何か   参照の有効期間 | [PDF](<lectures/chap4/第２９章　ライフタイムとは何か（参照の有効期間）.pdf>) | [コード](chap4/section29/) |
| 30 | ライフタイム注釈   'aの使い方 | [PDF](<lectures/chap4/第３０章　ライフタイム注釈を使おう（`'a` の使い方）.pdf>) | [コード](chap4/section30/) |

### 第5部：Rust応用

| 章 | 内容 | 授業ノート | サンプル |
|---:|---|---|---|
| 31 | モジュールを使おう  mod、pub | [PDF](<lectures/chap5/第３１章　モジュールを使おう（mod、pub）.pdf>) | [コード](chap5/section31/) |
| 32 | クレートを使おう  外部ライブラリ | [PDF](<lectures/chap5/第３２章　クレートを使おう（ライブラリと依存関係）.pdf>) | [コード](chap5/section32/) |
| 33 | ジェネリクス  汎用的な関数と型 | [PDF](<lectures/chap5/第３３章　ジェネリクスを使おう（汎用的な関数と型）.pdf>) | [コード](chap5/section33/) |
| 34 | トレイト  共通の振る舞い | [PDF](<lectures/chap5/第３４章　トレイトを使おう（共通の振る舞い）.pdf>) | [コード](chap5/section34/) |
| 35  | 参照カウントで共有しよう  `Rc<T>`、`Arc<T>` | [PDF](<lectures/chap5/第３５章　参照カウントで共有しよう.pdf>) | [コード](chap5/section35/) |
| 36 | クロージャ  無名関数 | [PDF](<lectures/chap5/第３６章　クロージャ（無名関数）.pdf>) | [コード](chap5/section36/) |
| 37 | イテレータ  map、filter、collect | [PDF](<lectures/chap5/第３７章　イテレータ（map、filter、collect）.pdf>) | [コード](chap5/section37/) |
| 38 | エラー処理  ?演算子、独自エラー | [PDF](<lectures/chap5/第３８章　エラー処理（？演算子、独自エラー）.pdf>) | [コード](chap5/section38/) |
| 39 | ファイル操作  ファイルの読み書き | ||
| 40 | テスト  #[test] | ||

### 第6部：Rust実践プログラム

| 章 | 講義タイトル | 学習内容 |
|---:|---|---|
| 41 | 簡易電卓を作ろう | 関数と条件分岐 |
| 42 | 数当てゲーム | 標準入力と乱数 |
| 43 | ToDoアプリを作ろう | 構造体とVec |
| 44 | CSVファイルを扱おう | ファイル操作 |
| 45 | 簡易データベースを作ろう | HashMapとファイル |
| 46 | 総合制作 | オリジナルアプリ |

## 動作確認環境

- Rust：rustc 1.100.1 (20ddd0171 2026-11-25)
- Visual Studio Code：Version 1.151.1

## 生成AIの利用

授業ノートとサンプルコードは、清水が示した指針の元、 (無課金)生成AIがノートとコードのドラフトを提案し、清水がすべてのノートとコードの修正・確認・編集を行い、レビューを生成AIに依頼しています。

### 利用生成AI (すべて無課金)

- Gemini : 初版ドラフト、MDフォーマットチェック
- ChatGPT : 第2版ドラフト
- Claude : 初回レビュー
- Copilot : 第2回レビュー

## License

Unless otherwise noted, the seminar materials (PDF documents, examples, and supplementary materials) are licensed under the **Creative Commons Attribution-NonCommercial-ShareAlike 4.0 International (CC BY-NC-SA 4.0)** license.

Copyright © 2026 Naohiko Shimizu <nshimizu@ip-arch.jp>.

You are free to share and adapt these materials, provided that:

- Appropriate credit is given to the original author.
- The materials are not used for commercial purposes.
- Adaptations are distributed under the same license.

License details: https://creativecommons.org/licenses/by-nc-sa/4.0/

Source: https://github.com/ip-arch/Rust_Seminar_for_C_Programmers

