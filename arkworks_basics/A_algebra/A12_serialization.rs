// 第 A12 课　规范序列化
// 在仓库根目录运行 cargo run --example A12_serialization
// 前置知识是第 A03 课的域元素和第 A10a 课的 G1 仿射点。
// 学习目标是用匹配的格式完成编码与解码往返，并处理输入截断。
//
// 预期输出（不含 Cargo 提示）
// Fr 编码 32 字节，解码值 42
// G1 压缩编码 48 字节，解码后恢复同一个点
// G1 未压缩编码 96 字节，解码后恢复同一个点
// 压缩编码截断到 47 字节，解码失败

use ark_bls12_381::{Fr, G1Affine};
use ark_ec::AffineRepr;
use ark_serialize::{CanonicalDeserialize, CanonicalSerialize, SerializationError};

fn main() -> Result<(), SerializationError> {
    // 1. 规范编码将域元素写入字节缓冲区，解码时用 Fr 指定要恢复的类型。
    let scalar = Fr::from(42_u64);
    let mut scalar_bytes = Vec::new();
    scalar.serialize_compressed(&mut scalar_bytes)?;
    let restored_scalar = Fr::deserialize_compressed(scalar_bytes.as_slice())?;
    assert_eq!(scalar_bytes.len(), 32);
    assert_eq!(restored_scalar, scalar);
    println!(
        "Fr 编码 {} 字节，解码值 {restored_scalar}",
        scalar_bytes.len()
    );

    // 2. 本例的 G1 点压缩后包含 x 坐标和标志位，解码时由此恢复 y 坐标。
    // deserialize_compressed 会校验解码后的点，包括检查它是否属于 G1 子群。
    let point = G1Affine::generator();
    let mut compressed = Vec::new();
    point.serialize_compressed(&mut compressed)?;

    let mut input = compressed.as_slice();
    let restored_point = G1Affine::deserialize_compressed(&mut input)?;
    assert_eq!(restored_point, point);
    // 解码函数读取一个对象。用剩余切片确认这份输入刚好用完。
    assert!(input.is_empty());
    assert_eq!(compressed.len(), 48);
    println!("G1 压缩编码 {} 字节，解码后恢复同一个点", compressed.len());

    // 3. 未压缩格式保存 x、y 两个坐标及标志位，使用对应的解码函数。
    let mut uncompressed = Vec::new();
    point.serialize_uncompressed(&mut uncompressed)?;
    let restored_point = G1Affine::deserialize_uncompressed(uncompressed.as_slice())?;
    assert_eq!(restored_point, point);
    assert_eq!(uncompressed.len(), 96);
    println!(
        "G1 未压缩编码 {} 字节，解码后恢复同一个点",
        uncompressed.len()
    );

    // 4. 易错点。丢掉一个字节使编码不完整，此时解码返回 Err。
    let truncated = &compressed[..compressed.len() - 1];
    let rejected = G1Affine::deserialize_compressed(truncated);
    assert!(rejected.is_err());
    println!("压缩编码截断到 {} 字节，解码失败", truncated.len());

    Ok(())
}

// 练习（先预测，再运行核对）
// 1. 将域元素改为 Fr::from(0_u64)，观察编码的字节数是否改变。
// 2. 用 deserialize_uncompressed 读取 compressed，检查返回的 Result。
// 3. 在 compressed 的末尾追加一个字节。用可变切片解码，观察还剩下多少字节。
