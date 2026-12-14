// 第 C06c 课　数字签名（RSA-PSS）
// 运行：cargo run --example C06c_rsa_pss
// 前置：第 C04 课的 RSA 公私钥和第 C01a 课的 SHA-256。
// 目标：用 RSA-PSS 对同一消息生成两份签名，观察随机盐的作用，并用公钥验签。
// 先想：同一私钥对同一消息签名两次，为什么签名不同也能通过验证？
//
// 预期输出（不含 Cargo 提示）
// RSA-PSS 参数：2048 位模数，SHA-256，32 字节盐
// 同一消息的两份签名不同，长度均为 256 字节
// 两份签名均通过验签
// 改动消息或换用另一把公钥，验签均失败
// 截短签名可解析，验签因长度不符而失败

use rand::rngs::OsRng;
use rsa::{
    RsaPrivateKey, RsaPublicKey,
    pss::{BlindedSigningKey, Signature, VerifyingKey},
    signature::{Keypair, RandomizedSigner, SignatureEncoding, Verifier},
};
use sha2::Sha256;

const KEY_BITS: usize = 2048;
const SALT_LEN: usize = 32;

fn main() {
    // 1. 用系统随机源生成签名专用的临时密钥，和第 C04 课的加密密钥各自独立。
    // rsa 0.9 的已知时序侧信道见 RUSTSEC-2023-0071。本例在本地使用临时教学密钥。
    // https://rustsec.org/advisories/RUSTSEC-2023-0071.html
    let mut rng = OsRng;
    let private_key = RsaPrivateKey::new(&mut rng, KEY_BITS).expect("生成 RSA 教学签名密钥");
    let signing_key = BlindedSigningKey::<Sha256>::new_with_salt_len(private_key, SALT_LEN);
    let verifying_key = signing_key.verifying_key();
    println!("RSA-PSS 参数：{KEY_BITS} 位模数，SHA-256，{SALT_LEN} 字节盐");

    // 2. 库对消息求摘要，并在 PSS 编码中加入每次独立生成的随机盐，再做 RSA 私钥运算。
    // https://www.rfc-editor.org/rfc/rfc8017.html#section-9.1.1
    let message = b"rust-arkworks: RSA-PSS";
    let first = signing_key
        .try_sign_with_rng(&mut rng, message)
        .expect("生成第一份签名");
    let second = signing_key
        .try_sign_with_rng(&mut rng, message)
        .expect("生成第二份签名");
    assert_ne!(first, second);
    let signature_len = first.encoded_len();
    assert_eq!(signature_len, KEY_BITS / 8);
    assert_eq!(second.encoded_len(), signature_len);
    println!("同一消息的两份签名不同，长度均为 {signature_len} 字节");

    // 3. 验签用 RSA 公钥运算恢复 PSS 编码，取出盐并重新计算哈希，再与编码中的哈希比较。
    // verifying_key() 保留签名方所选的 SHA-256 和盐长度。
    verifying_key
        .verify(message, &first)
        .expect("第一份签名有效");
    verifying_key
        .verify(message, &second)
        .expect("第二份签名有效");
    println!("两份签名均通过验签");

    // 4. 保留第一份签名，分别改一个消息字节或用另一组 RSA 密钥的公钥验签。
    let modified_message = b"rust-arkworks: RSA-PST";
    assert!(verifying_key.verify(modified_message, &first).is_err());
    let other_private = RsaPrivateKey::new(&mut rng, KEY_BITS).expect("生成另一把 RSA 教学密钥");
    let other_public = RsaPublicKey::from(&other_private);
    let other_verifier = VerifyingKey::<Sha256>::new_with_salt_len(other_public, SALT_LEN);
    assert!(other_verifier.verify(message, &first).is_err());
    println!("改动消息或换用另一把公钥，验签均失败");

    // 5. 这个版本的 Signature::try_from 记住字节长度。验签时才核对长度是否等于模数字节数。
    let encoded = first.to_bytes();
    let decoded = Signature::try_from(encoded.as_ref()).expect("解析完整签名");
    assert_eq!(decoded, first);
    let truncated = Signature::try_from(&encoded[..signature_len - 1]).expect("解析截短签名");
    assert!(verifying_key.verify(message, &truncated).is_err());
    println!("截短签名可解析，验签因长度不符而失败");
}

// 练习（先预测，再运行核对）
// 1. 用原公钥和另一种盐长度创建验签器，观察原签名的验签结果。
// 2. 编码第一份签名并翻转其中一个比特，观察恢复签名对象与验签分别返回什么。
//
// 接口练习
// 在完整签名的编码前加一个零字节。用 rsa::pss::Signature::try_from 解析，
// 检查 encoded_len 如何变化，再用原消息和公钥验签。
