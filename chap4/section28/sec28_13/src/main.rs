fn calculate_checksum(data: &[u8]) -> u8 {
    let mut sum = 0u8;

    for byte in data {
        sum = sum.wrapping_add(*byte);
    }
    sum
}

fn main() {
    // 1. 組込み環境を想定した固定長配列（受信バッファ 8バイト）
    let rx_buffer: [u8; 8] = [0xAA, 0x01, 0x10, 0x20, 0x11, 0x22, 0x33, 0x44];
    let received_len = 4; // 実際に受信したのは先頭4バイトのみ

    // 実際に受信した範囲だけをスライス（&[u8]）として渡す
    let sum1 = calculate_checksum(&rx_buffer[..received_len]);
    println!("UART受信データ(4バイト)のチェックサム: 0x{:02X}", sum1);

    // 2. 配列全体を渡す場合（&[u8; 8] から &[u8] へ自動型強制される）
    let sum2 = calculate_checksum(&rx_buffer);
    println!("バッファ全体(8バイト)のチェックサム: 0x{:02X}", sum2);

    // 3. 標準環境の Vec<u8> を渡す場合（&Vec<u8> から &[u8] へ自動型強制される）
    let packet = vec![0xAA, 0x01, 0x10, 0x20];
    let sum3 = calculate_checksum(&packet);
    println!("Vec<u8>のチェックサム: 0x{:02X}", sum3);
}