// 第 Z02 课　承诺与打开
// 运行：cargo run --example Z02_commitment_opening
// 前置：第 C01a 课的 SHA-256 分段输入和第 Z01 课的随机源。
// 目标：先固定承诺，稍后给出消息与随机盐，分别检查两者被改动时的结果。
// 先想：消息只有 0 和 1 两种选择，若在承诺阶段同时公开盐，还能隐藏选择吗？
//
// 预期输出（不含 Cargo 提示）
// 固定测试向量的 SHA-256 摘要核对通过
// 原消息与盐打开成功：true
// 只改消息，打开成功：false
// 只改盐，打开成功：false

#[path = "../shared/hex.rs"]
mod hex;

use hex::to_hex;
use rand::{RngCore, rngs::OsRng};
use sha2::{Digest, Sha256};

const DOMAIN: &[u8] = b"rust-arkworks/Z02/commit/v1";
type Salt = [u8; 32];
type Commitment = [u8; 32];

fn commit(message: u64, salt: &Salt) -> Commitment {
    // 双方约定标签、顺序、长度和字节序。消息固定为 8 字节，盐固定为 32 字节。
    // 这样无需猜测消息在哪个字节结束。标签把这里的哈希输入与其他用途区分开。
    let mut hasher = Sha256::new();
    hasher.update(DOMAIN);
    hasher.update(message.to_be_bytes());
    hasher.update(salt);
    hasher.finalize().into()
}

fn verify_opening(received: &Commitment, message: u64, salt: &Salt) -> bool {
    commit(message, salt) == *received
}

fn main() {
    // 1. 固定向量仅用于核对字节布局。盐依次为 00、01、…、1f，消息为大端整数 3。
    let test_salt = std::array::from_fn(|i| i as u8);
    let digest = commit(3, &test_salt);
    assert_eq!(
        to_hex(&digest),
        "cd5bfee1e47756d1b890aec2967413392e74be1b24d2a79575de7b61992bd1e9"
    );
    println!("固定测试向量的 SHA-256 摘要核对通过");

    // 2. 承诺阶段。每次重新抽取随机盐，只发送摘要，暂时保留消息和盐。
    let message = 3;
    let mut salt = [0; 32];
    OsRng.fill_bytes(&mut salt);
    let received = commit(message, &salt);

    // 3. 打开阶段。接收方拿到消息和盐，与此前保存的摘要比较。
    let valid = verify_opening(&received, message, &salt);
    assert!(valid);
    println!("原消息与盐打开成功：{valid}");

    let changed_message = verify_opening(&received, message + 1, &salt);
    assert!(!changed_message);
    println!("只改消息，打开成功：{changed_message}");

    let mut changed_salt = salt;
    changed_salt[0] ^= 1;
    let changed_randomness = verify_opening(&received, message, &changed_salt);
    assert!(!changed_randomness);
    println!("只改盐，打开成功：{changed_randomness}");
}

// 隐藏性关心打开前能否分辨消息。这里需要保密且难以预测的随机盐，以及对哈希的适当假设。
// 绑定性关心能否用两条不同消息打开同一承诺。本例中这样的两份打开会给出一个哈希碰撞。
// 上述断言只核对具体输入。打开成功也不意味着消息满足第 Z00 课的平方关系。
//
// 练习
// 1. 假设消息只能是 0 或 1。使用上面的公开测试盐，计算两个候选摘要并比较。
// 2. 把双方之一的消息编码换成小端，预测哪一项检查会失败。为什么用消息 0 看不出差异？
//
// 接口练习
// 将 DOMAIN、消息字节和盐拼成一个 Vec<u8>，用 Sha256::digest 一次性计算并与 commit 核对。
