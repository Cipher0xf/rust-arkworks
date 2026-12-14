// 第 A12 课　规范序列化
// 运行：cargo run --example A12_canonical_serialization
// 前置：第 A03 课的域元素和第 A10a 课的 G1 仿射点。
// 目标：按匹配的格式编码和解码，检查解码后是否还有剩余字节，并识别截断错误。
// 先想：成功读出一个压缩点，能否说明输入字节已经耗尽？
//
// 预期输出（不含 Cargo 提示）
// Fr 编码 32 字节，解码值 42
// G1 压缩编码 48 字节，解码后恢复同一个点
// G1 未压缩编码 96 字节，解码后恢复同一个点
// 读出一个点后，仍剩 1 字节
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
    // CanonicalSerialize 的大小接口给出编码所需的字节数，可以据此预先分配缓冲区。
    let compressed_size = point.compressed_size();
    let mut compressed = Vec::with_capacity(compressed_size);
    point.serialize_compressed(&mut compressed)?;

    let mut remaining_input = compressed.as_slice();
    let restored_from_compressed = G1Affine::deserialize_compressed(&mut remaining_input)?;
    assert_eq!(restored_from_compressed, point);
    // 解码一次只读取一个对象。对切片的可变引用让切片指向尚未读取的部分，检查它是否为空即可确认输入恰好用完。
    assert!(remaining_input.is_empty());
    assert_eq!(compressed.len(), compressed_size);
    assert_eq!(compressed_size, 48);
    println!("G1 压缩编码 {} 字节，解码后恢复同一个点", compressed.len());

    // 3. 未压缩格式保存 x、y 两个坐标及标志位，使用对应的解码函数。
    let uncompressed_size = point.uncompressed_size();
    let mut uncompressed = Vec::with_capacity(uncompressed_size);
    point.serialize_uncompressed(&mut uncompressed)?;
    let restored_from_uncompressed = G1Affine::deserialize_uncompressed(uncompressed.as_slice())?;
    assert_eq!(restored_from_uncompressed, point);
    assert_eq!(uncompressed.len(), uncompressed_size);
    assert_eq!(uncompressed_size, 96);
    println!(
        "G1 未压缩编码 {} 字节，解码后恢复同一个点",
        uncompressed.len()
    );

    // 4. 多一个字节时，解码第一个点仍会成功。只允许一个点的消息应另行拒绝尾随数据。
    let mut frame = compressed.clone();
    frame.push(0xff);
    let mut unread = frame.as_slice();
    assert_eq!(G1Affine::deserialize_compressed(&mut unread)?, point);
    assert_eq!(unread, &[0xff]);
    println!("读出一个点后，仍剩 {} 字节", unread.len());

    // 少一个字节时，连第一个点都读不完整。
    let truncated = &compressed[..compressed.len() - 1];
    let rejected = G1Affine::deserialize_compressed(truncated);
    assert!(rejected.is_err());
    println!("压缩编码截断到 {} 字节，解码失败", truncated.len());

    Ok(())
}

// 练习（先预测，再运行核对）
// 1. 将域元素改为 Fr::from(0_u64)，观察编码的字节数是否改变。
// 2. 用 deserialize_uncompressed 读取 compressed，检查返回的 Result。
//
// 接口练习
// 把 point 与 −point 依次 serialize_compressed 到同一个 Vec。再用同一个对切片的可变引用解码两次，
// 借助 compressed_size 核对第一次解码后还剩多少字节，并确认第二次解码后切片为空。
