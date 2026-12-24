# Rust Seminar for C Programmer

`Copyright (c) Naohiko Shimizu <nshimizu@ip-arch.jp>, 2026 All rights researved.`

Visual Studio Code Rust 言語を学ぶセミナー教材です。
C言語を少し学んだことのある人をターゲットとしています。

授業ノート (PDF) は [`lectures/`](lectures/) に、サンプルコードは `chap*` などのフォルダに入っています。
対応は、下の[レッスン一覧](#レッスン一覧)を見てください。

## 使い方 

1. 第１部にVS Code上でRust開発を行うための手順をまとめました。第１部のノートを参考にRust/VS Codeなど必要なソフトウェアをインストールしてください。
  Rustと対比するためのC言語は、Visual Cをインストールしていることを前提にしています。
2. Visual Studio Codeで「フォルダーを開く」→ このフォルダーを選ぶ
3. VS CodeのExplorerから`chap1>sec5_ex1>src>main.rs` を開き、F5キーを押す
4. ビルド、実行ができれば成功


## レッスン一覧

「授業ノート」は [`lectures/`](lectures/) の PDF、「サンプル」はそのレッスンのコードのフォルダです。
「Elecrow」は、元にした Elecrow 公式レッスンの番号です。

### 第１部: 概要と開発環境導入

| 章 | 内容 | 授業ノート | サンプル |
|---|---|---|---|
| 1 | Rustとは何か| [PDF](<lectures/chap1/第１章：Rustとは何か.pdf>) | [コード](chap1/) |
| 2 | Rustをインストールしよう| [PDF](<lectures/chap1/第２章：Rustをインストールしよう.pdf>) | - |
| 3 | Cargoパッケージの作成| [PDF](<lectures/chap1/第３章：Cargoパッケージの作成.pdf>) | - |
| 4 | VS-Codeでの開発| [PDF](<lectures/chap1/第４章：VS-Codeでの開発.pdf>) | - |
| 5 | 第５章：Rustプログラムの構造| [PDF](<lectures/第１部/第５章：Rustプログラムの構造.pdf>) | [コード](chap1/) |
  
             
 
 
 
 
### 第２部: Rustの基本文法

| 章 | 内容 | 授業ノート | サンプル |
|---|---|---|---|
| 6 | 変数を使おう（let、mut、定数）| [PDF](<lectures/chap2/第6章：変数を使おう（let、mut、定数）.pdf>) | [コード](chap2/section6/) |
| 7 | データ型を覚えよう（整数、浮動小数点、bool、char）| [PDF](<lectures/chap2/第7章：データ型を覚えよう（整数、浮動小数点、bool、char）.pdf>) | [コード](chap2/section7/)  |
| 8 | 演算子を使おう（算術、比較、論理、ビット演算）| [PDF](<lectures/chap2/第8章：演算子を使おう（算術、比較、論理、ビット演算）.pdf>) | [コード](chap2/section8/) |
| 9 | 文字列を扱おう（`String、&str`）| [PDF](<lectures/chap2/'第9章：文字列を扱おう（String、&str）.pdf'>) | [コード](chpa2/section9/) |
| 10 | 標準入力からデータを読み込もう| [PDF](<lectures/chap2/ 第10章：標準入力からデータを読み込もう.pdf>) | [コード](chpa2/section10/) |


| 章 | 内容 | Elecrow | 授業ノート | サンプル |
|---|---|---|---|---|
| 11 | 条件分岐を使おう（if、else、match）| [PDF](<lectures/chap2/第11章：条件分岐を使おう（if、else、match）.pdf>) | [コード](chap2/section11/) |
| 12 | 繰り返し処理を使おう（loop、while、for）| [PDF](<lectures/chap2/第12章：繰り返し処理を使おう（loop、while、for）.pdf   >) | [コード](chap2/section12/) |
| 13 | 配列とタプル（配列、タプル、スライス）| [PDF](<lectures/chap2/第13章：配列とタプル（配列、タプル、スライス）.pdf>) | [コード](chap2/section12/) |
| 14 | 関数を作ろう（fn、引数、戻り値）| [PDF](<lectures/chap2/第14章：関数を作ろう（fn、引数、戻り値）.pdf>) | [コード](chap2/section12/) |


## 第３部以降は随時追加します。

### 第３部 スコープとデータ構造


| 章   | 講義タイトル        | 学習内容      |
| --- | ------------- | --------- |
| 15  | スコープを理解しよう    | 変数の有効範囲   |
| 16  | 構造体を使おう       | struct    |
| 17  | 列挙型を使おう       | enum      |
| 18  | Option型を理解しよう | Some、None |
| 19  | Result型を理解しよう | Ok、Err    |
| 20  | Vecを使おう       | 可変長配列     |
| 21  | HashMapを使おう   | キーと値の管理   |

### 第４部 所有権

| 章   | 講義タイトル     | 学習内容           |
| --- | ---------- | -------------- |
| 22  | 所有権とは何か    | Rustのメモリ管理     |
| 23  | ムーブを理解しよう  | 所有権の移動         |
| 24  | CloneとCopy | 値の複製           |
| 25  | 参照を理解しよう   | &による参照         |
| 26  | 可変参照を使おう   | &mut           |
| 27  | 借用のルール     | 不変参照と可変参照      |
| 28  | スライスを使おう   | 文字列スライス、配列スライス |
| 29  | ライフタイムとは何か | 参照の有効期間        |
| 30  | ライフタイム注釈   | 'aの使い方         |



### 第５部 Rust 応用

| 章   |           | 講義タイトル 学習内容        |
| --- | --------- | ------------------ |
| 31  | モジュールを使おう | mod、pub            |
| 32  | クレートを使おう  | 外部ライブラリ            |
| 33  | ジェネリクス    | 汎用的な関数と型           |
| 34  | トレイト      | 共通の振る舞い            |
| 35  | クロージャ     | 無名関数               |
| 36  | イテレータ     | map、filter、collect |
| 37  | エラー処理     | ?演算子、独自エラー         |
| 38  | ファイル操作    | ファイルの読み書き          |
| 39  | テスト       | #[test]            |



### 第６部 Rust実践プログラム

| 章   | 講義タイトル       | 学習内容         |
| --- | ------------ | ------------ |
| 40  | 簡易電卓を作ろう     | 関数と条件分岐      |
| 41  | 数当てゲーム       | 標準入力と乱数      |
| 42  | ToDoアプリを作ろう  | 構造体とVec      |
| 43  | CSVファイルを扱おう  | ファイル操作       |
| 44  | 簡易データベースを作ろう | HashMapとファイル |
| 45  | 総合制作         | オリジナルアプリ     |


## 注意

- サンプルはrustc 1.100.1 (20ddd0171 2026-11-25) で確認しています。
- VS Codeは、Version 1.151.1で確認しています。

## License

Unless otherwise noted, the seminar materials (PDF documents, examples, and supplementary materials) are licensed under the **Creative Commons Attribution-NonCommercial-ShareAlike 4.0 International (CC BY-NC-SA 4.0)** license.

Copyright © 2026 Naohiko Shimizu <nshimizu@ip-arch.jp>.

You are free to share and adapt these materials, provided that:

- Appropriate credit is given to the original author.
- The materials are not used for commercial purposes.
- Adaptations are distributed under the same license.

License details: https://creativecommons.org/licenses/by-nc-sa/4.0/

Source: https://github.com/ip-arch/Rust-Seminar-for-C-Programmer

