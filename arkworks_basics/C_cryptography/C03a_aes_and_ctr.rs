// 第 C03a 课　分组密码（AES 与 CTR 模式）
// 在仓库根目录运行 cargo run --example C03a_aes_and_ctr
// 前置知识是第 A00 课的 Cargo 示例，以及 Rust 的字节数组、可变切片和异或。
// 学习目标是用标准向量核对 AES-128 的单块输出，再观察 CTR 如何处理跨分组的消息。
//
// 预期输出（不含 Cargo 提示）
// AES-128 加密初始计数器 = ec8cdf7398607cb0f2d21675ea9ea1e4
// CTR 密文（20 字节）= 874d6191b620e3261bef6864990db6ce9806f66b
// 两个分组中的密文均等于明文与密钥流的异或
// CTR 解密恢复明文：true

use aes::{
    Aes128,
    cipher::{BlockEncrypt, KeyInit, KeyIvInit, StreamCipher},
};
use ctr::Ctr128BE;

type Aes128Ctr = Ctr128BE<Aes128>;

// NIST SP 800-38A 附录 F.5.1 提供公开密钥、初始计数器与完整向量。
// https://nvlpubs.nist.gov/nistpubs/Legacy/SP/nistspecialpublication800-38a.pdf#page=62
const FIRST_OUTPUT_BLOCK: &str = "ec8cdf7398607cb0f2d21675ea9ea1e4";
const CIPHERTEXT_PREFIX: &str = "874d6191b620e3261bef6864990db6ce9806f66b";

fn main() {
    let key = [
        0x2b, 0x7e, 0x15, 0x16, 0x28, 0xae, 0xd2, 0xa6, 0xab, 0xf7, 0x15, 0x88, 0x09, 0xcf, 0x4f,
        0x3c,
    ];
    let initial_counter = [
        0xf0, 0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa, 0xfb, 0xfc, 0xfd, 0xfe,
        0xff,
    ];

    // 1. AES-128 使用 16 字节密钥。每次单块调用处理一个 16 字节分组。
    // 此处加密初始计数器块。标准向量将结果列为第一个输出块。
    let aes = Aes128::new(&key.into());
    let mut first_keystream = initial_counter.into();
    aes.encrypt_block(&mut first_keystream);
    let first_keystream_hex = to_hex(&first_keystream);
    assert_eq!(first_keystream_hex, FIRST_OUTPUT_BLOCK);
    println!("AES-128 加密初始计数器 = {first_keystream_hex}");

    // 2. 取向量明文的前 20 字节。第二个分组只用掉对应密钥流的前 4 字节。
    // Ctr128BE 把整个初始计数器块视为大端整数，依次对不同计数器块调用 AES。
    // 这里初始块以 feff 结尾，下一个计数器块以 ff00 结尾。
    let plaintext = [
        0x6b, 0xc1, 0xbe, 0xe2, 0x2e, 0x40, 0x9f, 0x96, 0xe9, 0x3d, 0x7e, 0x11, 0x73, 0x93, 0x17,
        0x2a, 0xae, 0x2d, 0x8a, 0x57,
    ];
    let mut ciphertext = plaintext;
    let mut encryptor = Aes128Ctr::new(&key.into(), &initial_counter.into());
    encryptor.apply_keystream(&mut ciphertext);
    let ciphertext_hex = to_hex(&ciphertext);
    assert_eq!(ciphertext_hex, CIPHERTEXT_PREFIX);
    println!("CTR 密文（{} 字节）= {ciphertext_hex}", ciphertext.len());

    // 用 AES 单独加密下一个计数器，再逐字节核对包括末尾 4 字节在内的 CTR 密文。
    let next_counter = u128::from_be_bytes(initial_counter)
        .checked_add(1)
        .expect("测试计数器可递增");
    let mut second_keystream = next_counter.to_be_bytes().into();
    aes.encrypt_block(&mut second_keystream);
    let direct_keystream = first_keystream.iter().chain(second_keystream.iter());
    for ((&plain_byte, &encrypted_byte), &stream_byte) in
        plaintext.iter().zip(&ciphertext).zip(direct_keystream)
    {
        assert_eq!(encrypted_byte, plain_byte ^ stream_byte);
    }
    println!("两个分组中的密文均等于明文与密钥流的异或");

    // 3. 接收方用相同的密钥与初始计数器新建状态，再异或一次即可复原明文。
    // 同一把密钥下，每次加密占用的计数器块范围都必须与此前的加密互不重叠。
    let mut recovered = ciphertext;
    let mut decryptor = Aes128Ctr::new(&key.into(), &initial_counter.into());
    decryptor.apply_keystream(&mut recovered);
    let recovered_plaintext = recovered == plaintext;
    assert!(recovered_plaintext);
    println!("CTR 解密恢复明文：{recovered_plaintext}");
}

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

// 练习（先预测，再运行核对）
// 1. 将明文缩短到 17 字节，核对密文长度和 CIPHERTEXT_PREFIX 的前 34 个十六进制字符。
// 2. 翻转密文的一个比特，观察解密后哪一位明文发生变化。
//
// 接口练习
// 为分段试验从相同的初始计数器新建一个 CTR 状态。连续对明文副本的 chunks_mut(7)
// 各段调用 apply_keystream，核对它与同一条明文的一次性加密结果是否一致。
//
// CTR 提供机密性。第 C03c 课的 AEAD 还会用标签验证密文的完整性。
