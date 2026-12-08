// 第 A12 课　规范序列化
// 在仓库根目录运行 cargo run --example A12_canonical_serialization
// 前置知识是第 A03 课的域元素和第 A10a 课的 G1 仿射点。
// 学习目标是按匹配的格式编码和解码，检查解码后是否还有剩余字节，并识别截断错误。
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

    // 2. G1 生成元的压缩格式保存 x 坐标，并用标志位指明 y 与 −y 中应取哪一个。
    // `G1Affine::deserialize_compressed` 根据曲线方程恢复 y，然后检查点是否属于 G1 子群。
    let point = G1Affine::generator();
    let mut compressed = Vec::new();
    point.serialize_compressed(&mut compressed)?;

    let mut remaining_input = compressed.as_slice();
    let restored_from_compressed = G1Affine::deserialize_compressed(&mut remaining_input)?;
    assert_eq!(restored_from_compressed, point);
    // 解码一次只读取一个对象。可变切片引用让切片指向尚未读取的部分，检查它是否为空即可确认输入恰好用完。
    assert!(remaining_input.is_empty());
    assert_eq!(compressed.len(), 48);
    println!("G1 压缩编码 {} 字节，解码后恢复同一个点", compressed.len());

    // 3. 未压缩格式保存 x、y 两个坐标及标志位，使用对应的解码函数。
    let mut uncompressed = Vec::new();
    point.serialize_uncompressed(&mut uncompressed)?;
    let restored_from_uncompressed = G1Affine::deserialize_uncompressed(uncompressed.as_slice())?;
    assert_eq!(restored_from_uncompressed, point);
    assert_eq!(uncompressed.len(), 96);
    println!(
        "G1 未压缩编码 {} 字节，解码后恢复同一个点",
        uncompressed.len()
    );

    // 4. 丢掉一个字节使编码不完整，此时解码返回 Err。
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
