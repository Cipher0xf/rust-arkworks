// 第 C02a 课　消息认证（HMAC-SHA-256）
// 运行：cargo run --example C02a_hmac
// 前置：第 C01a 课的 SHA-256、字节切片和分段输入。
// 目标：用共享密钥生成认证标签，核对标准向量，并用库接口验证收到的标签。
// 先想：消息不变，只更换验证密钥，原标签还能通过吗？
//
// 预期输出（不含 Cargo 提示）
// HMAC-SHA-256("Hi There") = b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7
// 原消息、密钥和标签通过验证
// 分别改动消息、标签或密钥，验证均失败

use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

// RFC 4231 §4.2 测试用例 1。
// https://www.rfc-editor.org/rfc/rfc4231.html#section-4.2
const EXPECTED_TAG_HEX: &str = "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7";

fn main() {
    // 1. HMAC 使用通信双方持有的共享密钥。这里使用公开测试向量给定的密钥。
    let key = [0x0b; 20];
    let message = b"Hi There";
    let mut sender = HmacSha256::new_from_slice(&key).expect("初始化 HMAC-SHA-256");
    sender.update(message);
    let tag = sender.finalize().into_bytes();

    // 用十六进制显示并核对公开向量。标签在线路上可以按 32 个原始字节传输。
    let tag_hex = format!("{tag:x}");
    assert_eq!(tag_hex, EXPECTED_TAG_HEX);
    println!("HMAC-SHA-256(\"Hi There\") = {tag_hex}");

    // 2. 接收方用自己的 HMAC 状态处理收到的消息，再用库接口校验收到的标签。
    assert!(verify_tag(&key, message, &tag));
    println!("原消息、密钥和标签通过验证");

    // 3. 每次只改一项。保留原标签并改动消息或密钥，也会导致验证失败。
    let mut changed_tag = tag;
    changed_tag[0] ^= 1;
    let mut changed_key = key;
    changed_key[0] ^= 1;
    assert!(!verify_tag(&key, b"Hi there", &tag));
    assert!(!verify_tag(&key, message, &changed_tag));
    assert!(!verify_tag(&changed_key, message, &tag));
    assert!(!verify_tag(&key, message, &tag[..tag.len() - 1]));
    println!("分别改动消息、标签或密钥，验证均失败");
}

fn verify_tag(key: &[u8], message: &[u8], tag: &[u8]) -> bool {
    let mut receiver = HmacSha256::new_from_slice(key).expect("初始化 HMAC-SHA-256");
    receiver.update(message);
    // verify_slice 检查完整标签的长度，并对等长标签作常量时间比较。
    receiver.verify_slice(tag).is_ok()
}

// 练习（先预测，再运行核对）
// 1. 分两次 update 输入 b"Hi " 和 b"There"，核对标签是否与标准向量相同。
// 2. 把标签复制到 Vec 后追加一个零字节，用 verify_tag 核对多一个字节时的结果。
//
// 接口练习
// 在 verify_tag 中观察 verify_slice 的原始返回值，分别匹配 Ok(()) 和 Err(error)。
//
// 第 C02b 课会用同一种 HMAC 构造提取与扩展密钥的 HKDF。
