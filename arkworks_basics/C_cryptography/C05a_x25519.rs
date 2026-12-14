// 第 C05a 课　椭圆曲线密钥协商（X25519）
// 运行：cargo run --example C05a_x25519
// 前置：第 A10a 课的曲线标量乘法、第 C02b 课的 HKDF，以及 Rust 的字节数组。
// 目标：用 G1 说明 ECDH 的共享点等式，再核对 X25519 向量并派生会话密钥。
// 先想：双方已算出相同的共享秘密，公钥拼接顺序不同会怎样？
//
// 预期输出（不含 Cargo 提示）
// G1 上 a(bG) = b(aG) = (ab)G：true
// 双方公钥符合 RFC 7748 向量：true
// X25519 共享秘密 = 4a5d9d5ba4ce2de1728e3bf480350f25e07e21c947d19e3376f09b3c1e161742
// 双方派生出相同的 32 字节会话密钥：true
// 全零共享秘密在派生密钥前被拒绝

use ark_bls12_381::{Fr, G1Projective};
use ark_ec::PrimeGroup;
use hkdf::Hkdf;
use sha2::Sha256;
use x25519_dalek::{X25519_BASEPOINT_BYTES, x25519};

// RFC 7748 §6.1 的公开测试向量。
// https://www.rfc-editor.org/rfc/rfc7748.html#section-6.1
const ALICE_SECRET: [u8; 32] = [
    0x77, 0x07, 0x6d, 0x0a, 0x73, 0x18, 0xa5, 0x7d, 0x3c, 0x16, 0xc1, 0x72, 0x51, 0xb2, 0x66, 0x45,
    0xdf, 0x4c, 0x2f, 0x87, 0xeb, 0xc0, 0x99, 0x2a, 0xb1, 0x77, 0xfb, 0xa5, 0x1d, 0xb9, 0x2c, 0x2a,
];
const BOB_SECRET: [u8; 32] = [
    0x5d, 0xab, 0x08, 0x7e, 0x62, 0x4a, 0x8a, 0x4b, 0x79, 0xe1, 0x7f, 0x8b, 0x83, 0x80, 0x0e, 0xe6,
    0x6f, 0x3b, 0xb1, 0x29, 0x26, 0x18, 0xb6, 0xfd, 0x1c, 0x2f, 0x8b, 0x27, 0xff, 0x88, 0xe0, 0xeb,
];
const ALICE_PUBLIC: [u8; 32] = [
    0x85, 0x20, 0xf0, 0x09, 0x89, 0x30, 0xa7, 0x54, 0x74, 0x8b, 0x7d, 0xdc, 0xb4, 0x3e, 0xf7, 0x5a,
    0x0d, 0xbf, 0x3a, 0x0d, 0x26, 0x38, 0x1a, 0xf4, 0xeb, 0xa4, 0xa9, 0x8e, 0xaa, 0x9b, 0x4e, 0x6a,
];
const BOB_PUBLIC: [u8; 32] = [
    0xde, 0x9e, 0xdb, 0x7d, 0x7b, 0x7d, 0xc1, 0xb4, 0xd3, 0x5b, 0x61, 0xc2, 0xec, 0xe4, 0x35, 0x37,
    0x3f, 0x83, 0x43, 0xc8, 0x5b, 0x78, 0x67, 0x4d, 0xad, 0xfc, 0x7e, 0x14, 0x6f, 0x88, 0x2b, 0x4f,
];
const EXPECTED_SHARED: &str = "4a5d9d5ba4ce2de1728e3bf480350f25e07e21c947d19e3376f09b3c1e161742";

fn main() {
    // 1. 用 BLS12-381 的 G1 演示 ECDH。Alice 和 Bob 各自保留标量，只交换公开点。
    let generator = G1Projective::generator();
    let a = Fr::from(3_u64);
    let b = Fr::from(5_u64);
    let alice_point = generator * a;
    let bob_point = generator * b;

    // 两边分别把自己的标量作用在对方的公开点上。标量乘法可结合，且 ab = ba。
    let alice_shared_point = bob_point * a;
    let bob_shared_point = alice_point * b;
    let expected_point = generator * (a * b);
    let same_point = alice_shared_point == expected_point && bob_shared_point == expected_point;
    assert!(same_point);
    println!("G1 上 a(bG) = b(aG) = (ab)G：{same_point}");

    // 2. X25519 使用 Curve25519。以基点的 u 坐标 9 为输入，输出 32 字节公钥。
    // x25519 接口负责标量处理、坐标编码和乘法。以下两把私钥都是公开的测试材料。
    let alice_public = x25519(ALICE_SECRET, X25519_BASEPOINT_BYTES);
    let bob_public = x25519(BOB_SECRET, X25519_BASEPOINT_BYTES);
    let public_keys_match = alice_public == ALICE_PUBLIC && bob_public == BOB_PUBLIC;
    assert!(public_keys_match);
    println!("双方公钥符合 RFC 7748 向量：{public_keys_match}");

    // 各方把自己的私钥字节和对方的公钥字节传给同一个 X25519 接口。
    let alice_shared = x25519(ALICE_SECRET, bob_public);
    let bob_shared = x25519(BOB_SECRET, alice_public);
    let shared_hex: String = alice_shared
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    assert_eq!(bob_shared, alice_shared);
    assert_eq!(shared_hex, EXPECTED_SHARED);
    // 这里显示的是 RFC 7748 已公开的测试值。
    println!("X25519 共享秘密 = {shared_hex}");

    // 3. 共享秘密用作 HKDF 的输入密钥材料。双方按相同的角色顺序把公钥放入 info。
    // 要把会话密钥绑定到对方的身份，协议还需验证收到的公钥，例如核对预先登记的公钥。
    let alice_key = derive_session_key(&alice_shared, &alice_public, &bob_public)
        .expect("RFC 7748 的共享秘密非零");
    let bob_key = derive_session_key(&bob_shared, &alice_public, &bob_public)
        .expect("RFC 7748 的共享秘密非零");
    let same_key = alice_key == bob_key;
    assert!(same_key);
    println!(
        "双方派生出相同的 {} 字节会话密钥：{same_key}",
        alice_key.len()
    );

    // 4. 低阶输入的测试用例。库的原始 x25519 接口会返回全零值，由调用方决定中止协商。
    let invalid_public = [0; 32];
    let invalid_shared = x25519(ALICE_SECRET, invalid_public);
    assert_eq!(invalid_shared, [0; 32]);
    assert!(derive_session_key(&invalid_shared, &alice_public, &invalid_public).is_none());
    println!("全零共享秘密在派生密钥前被拒绝");
}

fn derive_session_key(
    shared_secret: &[u8; 32],
    alice_public: &[u8; 32],
    bob_public: &[u8; 32],
) -> Option<[u8; 32]> {
    // RFC 7748 §6.1 给出遍历全部字节并按位或的全零检查方式。
    let combined = shared_secret.iter().fold(0, |acc, &byte| acc | byte);
    if combined == 0 {
        return None;
    }

    let mut info = b"rust-arkworks:v1:x25519:session-key".to_vec();
    info.extend_from_slice(alice_public);
    info.extend_from_slice(bob_public);
    let hkdf = Hkdf::<Sha256>::new(None, shared_secret);
    let mut key = [0; 32];
    hkdf.expand(&info, &mut key).expect("扩展 32 字节会话密钥");
    Some(key)
}

// 练习（先预测，再运行核对）
// 1. 把 G1 演示中的 b 改为 7，检查双方的共享点是否仍等于 (ab)G。
// 2. 只在 Bob 派生密钥时交换 info 中的公钥次序，检查两把会话密钥的比较结果。
//
// 接口练习
// 1. 将 X25519_BASEPOINT_BYTES 同时用作 x25519 的两个输入，核对 RFC 7748 §5.2 的一次迭代向量。
// 2. 用 Hkdf::<Sha256>::extract 提取，再用它返回的 HKDF 上下文调用 expand，核对会话密钥。
//
// 第 C05b 课会用同样的共享点关系加密曲线点。第 C05c 课使用 HPKE 自己的密钥派生流程。
