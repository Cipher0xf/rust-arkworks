// 第 C06a 课　Ed25519 签名
// 运行：cargo run --example C06a_ed25519
// 前置：第 A10a 课的曲线群、第 C01a 课的哈希和 Rust 的字节数组。
// 目标：使用私钥签名和公钥验签，核对标准向量，并观察消息或公钥改变时的结果。
// 先想：签名字节能被解析，是否意味着消息通过了验签？
//
// 预期输出（不含 Cargo 提示）
// 32 字节的公钥和 64 字节的签名与 RFC 8032 向量一致
// 原消息通过验签：true
// 改动消息后验签失败：true
// 换用另一把公钥后验签失败：true
// 改动后的 64 字节签名可解析，严格验签失败

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};

// RFC 8032 §7.1 TEST 2。SEED 是公开的 32 字节测试种子。
// https://www.rfc-editor.org/rfc/rfc8032.html#section-7.1
const SEED: [u8; 32] = [
    0x4c, 0xcd, 0x08, 0x9b, 0x28, 0xff, 0x96, 0xda, 0x9d, 0xb6, 0xc3, 0x46, 0xec, 0x11, 0x4e, 0x0f,
    0x5b, 0x8a, 0x31, 0x9f, 0x35, 0xab, 0xa6, 0x24, 0xda, 0x8c, 0xf6, 0xed, 0x4f, 0xb8, 0xa6, 0xfb,
];
const EXPECTED_PUBLIC_KEY: [u8; 32] = [
    0x3d, 0x40, 0x17, 0xc3, 0xe8, 0x43, 0x89, 0x5a, 0x92, 0xb7, 0x0a, 0xa7, 0x4d, 0x1b, 0x7e, 0xbc,
    0x9c, 0x98, 0x2c, 0xcf, 0x2e, 0xc4, 0x96, 0x8c, 0xc0, 0xcd, 0x55, 0xf1, 0x2a, 0xf4, 0x66, 0x0c,
];
const EXPECTED_SIGNATURE: [u8; 64] = [
    0x92, 0xa0, 0x09, 0xa9, 0xf0, 0xd4, 0xca, 0xb8, 0x72, 0x0e, 0x82, 0x0b, 0x5f, 0x64, 0x25, 0x40,
    0xa2, 0xb2, 0x7b, 0x54, 0x16, 0x50, 0x3f, 0x8f, 0xb3, 0x76, 0x22, 0x23, 0xeb, 0xdb, 0x69, 0xda,
    0x08, 0x5a, 0xc1, 0xe4, 0x3e, 0x15, 0x99, 0x6e, 0x45, 0x8f, 0x36, 0x13, 0xd0, 0xf1, 0x1d, 0x8c,
    0x38, 0x7b, 0x2e, 0xae, 0xb4, 0x30, 0x2a, 0xee, 0xb0, 0x0d, 0x29, 0x16, 0x12, 0xbb, 0x0c, 0x00,
];

fn main() {
    // 1. 从测试种子构造签名私钥，将原消息交给 sign。Ed25519 在算法内部使用 SHA-512。
    // 对同一把私钥和同一条消息，Ed25519 生成相同的签名。
    let signing_key = SigningKey::from_bytes(&SEED);
    let message = [0x72];
    let public_key_bytes = signing_key.verifying_key().to_bytes();
    let signature_bytes = signing_key.sign(&message).to_bytes();
    assert_eq!(public_key_bytes, EXPECTED_PUBLIC_KEY);
    assert_eq!(signature_bytes, EXPECTED_SIGNATURE);
    println!(
        "{} 字节的公钥和 {} 字节的签名与 RFC 8032 向量一致",
        public_key_bytes.len(),
        signature_bytes.len()
    );

    // 2. 验签方从字节恢复公钥与签名。verify_strict 会检查公钥和签名中编码的点 R，并拒绝低阶点。
    // 将签名归属于特定发送方时，验签方需要核实公钥的来源。
    let verifying_key = VerifyingKey::from_bytes(&public_key_bytes).expect("解析 Ed25519 公钥");
    let signature = Signature::from_slice(&signature_bytes).expect("解析 Ed25519 签名");
    let verified = verifying_key.verify_strict(&message, &signature).is_ok();
    assert!(verified);
    println!("原消息通过验签：{verified}");

    // 3. 保留签名，每次只改变一个验签输入。
    let changed_message = [message[0] ^ 1];
    let changed_message_rejected = verifying_key
        .verify_strict(&changed_message, &signature)
        .is_err();
    let other_public_key = SigningKey::from_bytes(&[0x42; 32]).verifying_key();
    assert_ne!(other_public_key, verifying_key);
    let wrong_key_rejected = other_public_key
        .verify_strict(&message, &signature)
        .is_err();
    assert!(changed_message_rejected && wrong_key_rejected);
    println!("改动消息后验签失败：{changed_message_rejected}");
    println!("换用另一把公钥后验签失败：{wrong_key_rejected}");

    // 4. 解析签名先检查长度。改动标量 S 的一个字节仍能解析，验签会检查实际内容。
    let mut changed_signature_bytes = signature_bytes;
    changed_signature_bytes[32] ^= 1;
    let changed_signature = Signature::from_slice(&changed_signature_bytes).expect("解析等长签名");
    assert!(
        verifying_key
            .verify_strict(&message, &changed_signature)
            .is_err()
    );
    println!("改动后的 64 字节签名可解析，严格验签失败");
}

// 练习（先预测，再运行核对）
// 1. 对同一条消息签名两次，比较完整的 64 字节签名。
// 2. 用原私钥为改动后的消息重新签名，再用原公钥验证这份新签名。
//
// 接口练习
// 从签名字节中去掉最后一个字节，观察 Signature::from_slice 的返回值。
