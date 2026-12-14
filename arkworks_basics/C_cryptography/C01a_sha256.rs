// 第 C01a 课　密码学哈希（SHA-256）
// 运行：cargo run --example C01a_sha256
// 前置：第 A00 课的 Cargo 示例，以及 Rust 的字节字符串和切片。
// 目标：区分原像、第二原像和碰撞，用标准向量核对摘要，再比较一次性与分段输入。
// 先想：分别输入 a 和 bc，与一次输入 abc 相比，摘要会改变吗？
//
// 预期输出（不含 Cargo 提示）
// SHA-256("abc") = ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
// 摘要长度：32 字节
// 分段摘要等于一次性摘要：true
// 加入换行后摘要改变：true

use sha2::{Digest, Sha256};

// NIST SHA-256 示例中的单块消息向量。
// https://csrc.nist.gov/csrc/media/projects/cryptographic-standards-and-guidelines/documents/examples/sha256.pdf#page=3
const ABC_DIGEST_HEX: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

fn main() {
    // 1. SHA-256 将输入字节映射到固定长度的摘要。Digest trait 提供一次性计算接口。
    // b"abc" 恰好包含三个字节 0x61、0x62、0x63。
    let message = b"abc";
    let digest = Sha256::digest(message);
    assert_eq!(digest.len(), 32);

    // 十六进制每两个字符表示一个字节，用来与公开向量中的摘要对照。
    let digest_hex = format!("{digest:x}");
    assert_eq!(digest_hex, ABC_DIGEST_HEX);
    println!("SHA-256(\"abc\") = {digest_hex}");
    println!("摘要长度：{} 字节", digest.len());

    // 2. SHA-256 内部按 64 字节分组处理。update() 接收任意长度的片段，按调用顺序拼接。
    // 两次调用依次输入 a 和 bc，合起来仍是 abc。
    // finalize() 完成计算并消耗本次哈希的状态。下一条消息需要新的状态。
    let mut hasher = Sha256::new();
    hasher.update(&message[..1]);
    hasher.update(&message[1..]);
    let streamed_digest = hasher.finalize();
    let same_digest = streamed_digest == digest;
    assert!(same_digest);
    println!("分段摘要等于一次性摘要：{same_digest}");

    // 3. 按字节检查输入。换行也是一个字节，所以 b"abc\n" 是另一条消息。
    let digest_changed = Sha256::digest(b"abc\n") != digest;
    assert!(digest_changed);
    println!("加入换行后摘要改变：{digest_changed}");

    // 区分三种安全性质时，先问哪些值已经给定。
    // 原像抗性。已知摘要时，难以找出能产生该摘要的输入。
    // 第二原像抗性。已知一条消息时，难以找出摘要相同的另一条消息。
    // 碰撞抗性。可自行选取两条消息时，难以找到摘要相同的两个不同输入。
    // 上面的一条断言只验证这两个具体输入的摘要不同。
}

// 练习（先预测，再运行核对）
// 1. 把分段位置移到第二个字节之后，再核对一次分段摘要。
// 2. 用空输入和 b"abc" 分别求摘要，核对两者的长度。
//
// 接口练习
// 取 [b'a'; 129]，借助切片的 chunks(17) 和 Digest::update 逐段输入，跨过内部分组边界。
// 将 finalize 的结果与 Digest::digest 计算的摘要对照。最后一段可能少于 17 字节。
//
// 第 C01b 课会把这些摘要字节用作默克尔树的节点值。
