// 第 C03b 课　流密码（ChaCha20）
// 运行：cargo run --example C03b_chacha20
// 前置：第 C03a 课的 CTR 模式、计数器和异或运算。
// 目标：核对 ChaCha20 生成的密钥流，用异或完成加解密，再观察重复使用密钥流的后果。
// 先想：两段明文使用相同的密钥流时，密文异或会抵消什么？
//
// 预期输出（不含 Cargo 提示）
// RFC 8439 密钥流块的前 16 字节：10f1e7e4d13b5915500fdd1fa32071c4
// 明文和密文长度：13 字节
// 使用同一段密钥流解密后恢复原文：true
// 重用密钥流时，两段密文的异或等于两段明文的异或：true

use chacha20::{
    ChaCha20,
    cipher::{KeyIvInit, StreamCipher, StreamCipherSeek},
};

const BLOCK_LEN: usize = 64;

// RFC 8439 §2.3.2 使用计数器 1，给出了完整的 64 字节密钥流块。
// https://www.rfc-editor.org/rfc/rfc8439.html#section-2.3.2
const EXPECTED_BLOCK: &str = concat!(
    "10f1e7e4d13b5915500fdd1fa32071c4",
    "c7d1f4c733c068030422aa9ac3d46c4e",
    "d2826446079faa0914c2d705d98b02a2",
    "b5129cd1de164eb9cbd083e8a2503c4e",
);

fn main() {
    // 1. 向量使用 32 字节密钥（0x00 到 0x1f）和 12 字节 nonce。
    // apply_keystream 将密钥流异或到缓冲区，对全零缓冲区调用就能得到原始密钥流。
    let key: [u8; 32] = std::array::from_fn(|index| index as u8);
    let nonce = [0, 0, 0, 9, 0, 0, 0, 0x4a, 0, 0, 0, 0];
    let mut keystream = [0; BLOCK_LEN];
    chacha20_at_counter_one(&key, &nonce).apply_keystream(&mut keystream);
    let keystream_hex: String = keystream.iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(keystream_hex, EXPECTED_BLOCK);
    println!("RFC 8439 密钥流块的前 16 字节：{}", &keystream_hex[..32]);

    // 2. 消息只占 13 字节，因此取密钥流的前 13 字节。逐字节核对密文等于明文异或密钥流。
    let plaintext = *b"ChaCha20 demo";
    let mut ciphertext = plaintext;
    chacha20_at_counter_one(&key, &nonce).apply_keystream(&mut ciphertext);
    for index in 0..plaintext.len() {
        assert_eq!(ciphertext[index], plaintext[index] ^ keystream[index]);
    }
    println!("明文和密文长度：{} 字节", ciphertext.len());

    // 接收方从相同密钥、nonce 和起始计数器产生相同的密钥流。一个字节异或同一个值两次会恢复原值。
    let mut decrypted = ciphertext;
    chacha20_at_counter_one(&key, &nonce).apply_keystream(&mut decrypted);
    assert_eq!(decrypted, plaintext);
    println!("使用同一段密钥流解密后恢复原文：{}", decrypted == plaintext);

    // 3. 用两条公开消息单独演示重复 nonce 的后果。两段密文相互异或时，相同的密钥流会抵消。
    // 使用同一密钥加密不同消息时，应为每条消息分配唯一的 nonce。
    let demo_nonce = [0x11; 12];
    let first = *b"public A";
    let second = *b"public B";
    let mut first_encrypted = first;
    let mut second_encrypted = second;
    chacha20_at_counter_one(&key, &demo_nonce).apply_keystream(&mut first_encrypted);
    chacha20_at_counter_one(&key, &demo_nonce).apply_keystream(&mut second_encrypted);
    let same_xor = (0..first.len()).all(|index| {
        (first_encrypted[index] ^ second_encrypted[index]) == (first[index] ^ second[index])
    });
    assert!(same_xor);
    println!("重用密钥流时，两段密文的异或等于两段明文的异或：{same_xor}");
}

fn chacha20_at_counter_one(key: &[u8; 32], nonce: &[u8; 12]) -> ChaCha20 {
    let mut cipher = ChaCha20::new(key.into(), nonce.into());
    // seek 的单位是字节。跳过计数器 0 对应的 64 字节就来到计数器 1。
    cipher.seek(BLOCK_LEN);
    cipher
}

// 练习（先预测，再运行核对）
// 1. 另用 65 字节的明文做往返。用 seek(2 * BLOCK_LEN) 直接定位计数器 2，
//    对一个零字节调用 apply_keystream，再核对它是否等于最后一字节明文与密文的异或。
// 2. 给第二条公开消息换一个 nonce，再比较密文的异或和明文的异或。
//
// 接口练习
// 分段试验和一次性试验分别新建状态，从同一初始位置处理同一条消息。
// 分段试验只在开始时定位一次，再用同一个状态连续处理两段。
//
// 第 C03c 课会用 ChaCha20-Poly1305 同时检查密文和关联数据的完整性。
