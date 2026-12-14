// 第 C06b 课　ECDSA 签名（P-256）
// 运行：cargo run --example C06b_ecdsa
// 前置：第 A10a 课的曲线标量乘法、第 A12 课的序列化和第 C01a 课的 SHA-256。
// 目标：从公开向量复算签名分量 r、s，再用 p256 签名、验签并比较两种编码。
// 先想：同一对 r、s 的定长编码和 DER 编码，长度一定相同吗？
//
// 预期输出（不含 Cargo 提示）
// r = efd48b2aacb6a8fd1140dd9cd45e81d69d2c877b56aaf991c34d0ea84eaf3716
// s = f7cb1c942d657c41d436c7a1b6e29f65f3e900dbb9aff4064dc4ab2f843acda8
// 库签名与复算结果一致，验签通过
// 定长编码 64 字节，DER 编码 72 字节，解码后签名相同
// 篡改消息后验签失败，两种截断编码均被拒绝

use p256::{
    ProjectivePoint, Scalar, U256,
    ecdsa::{
        Signature, SigningKey,
        signature::{Signer, Verifier},
    },
    elliptic_curve::{
        bigint::ArrayEncoding, ff::PrimeField, ops::Reduce, point::AffineCoordinates,
    },
};
use sha2::{Digest, Sha256};

// RFC 6979 附录 A.2.5 中 P-256 对消息 sample 使用 SHA-256 的测试向量。
// https://www.rfc-editor.org/rfc/rfc6979.html#appendix-A.2.5
const TEST_PRIVATE_KEY: &str = "C9AFA9D845BA75166B5C215767B1D6934E50C3DB36E89B127B8A622B120F6721";
const TEST_NONCE: &str = "A6E3C57DD01ABE90086538398355DD4C3B17AA873382B0F24D6129493D8AAD60";
const EXPECTED_R: &str = "efd48b2aacb6a8fd1140dd9cd45e81d69d2c877b56aaf991c34d0ea84eaf3716";
const EXPECTED_S: &str = "f7cb1c942d657c41d436c7a1b6e29f65f3e900dbb9aff4064dc4ab2f843acda8";

fn main() {
    // 1. 从公开向量读取私钥 d 和临时标量 k。两者都在 1 到 n - 1 之间。
    // 固定 k 只用于复算这组公开数据，正常签名由库为指定密钥和消息派生 k。
    let message = b"sample";
    let private_key = U256::from_be_hex(TEST_PRIVATE_KEY).to_be_byte_array();
    let nonce = U256::from_be_hex(TEST_NONCE).to_be_byte_array();
    let d = Scalar::from_repr(private_key).expect("测试私钥是有效标量");
    assert_ne!(d, Scalar::ZERO);
    let k = Scalar::from_repr(nonce).expect("测试临时标量在标量域内");
    let k_inverse = k.invert().expect("测试临时标量非零");

    // 曲线坐标模素数 p 运算，签名标量模基点的阶 n 运算。
    // 先算点 kG，再把它的横坐标按 n 取模得到 r。
    let point = (ProjectivePoint::GENERATOR * k).to_affine();
    let r = <Scalar as Reduce<U256>>::reduce_bytes(&point.x());

    // P-256 的阶和 SHA-256 摘要都是 256 位。将摘要按大端解释为整数，在标量域中取模得到 z。
    // 在标量域计算 s = k⁻¹(z + rd) mod n。
    let z = <Scalar as Reduce<U256>>::reduce_bytes(&Sha256::digest(message));
    let s = k_inverse * (z + r * d);
    let r_bytes = r.to_repr();
    let s_bytes = s.to_repr();
    assert_eq!(format!("{r_bytes:x}"), EXPECTED_R);
    assert_eq!(format!("{s_bytes:x}"), EXPECTED_S);
    println!("r = {r_bytes:x}");
    println!("s = {s_bytes:x}");

    // 2. Signer 接收原消息，由库计算摘要并按 RFC 6979 派生 k。
    // Verifier 用对应的公钥检查消息和签名。
    let signing_key = SigningKey::from_bytes(&private_key).expect("构造测试签名密钥");
    let verifying_key = signing_key.verifying_key();
    let signature: Signature = signing_key.sign(message);
    let recomputed = Signature::from_scalars(r_bytes, s_bytes).expect("r、s 均为有效签名分量");
    assert_eq!(signature, recomputed);
    verifying_key.verify(message, &signature).expect("验签通过");
    println!("库签名与复算结果一致，验签通过");

    // 3. 定长编码依次写入各 32 字节的大端 r 和 s。DER 用 ASN.1 序列包装两个整数，
    // 本向量中两者的最高位都为 1，DER 为各自加入一个零字节来表示正数。
    let fixed = signature.to_bytes();
    let der = signature.to_der();
    let der_bytes = der.as_bytes();
    assert_eq!(fixed.len(), 64);
    assert_eq!(der_bytes.len(), 72);
    let from_fixed = Signature::from_slice(&fixed).expect("解码定长签名");
    let from_der = Signature::from_der(der_bytes).expect("解码 DER 签名");
    assert_eq!(from_fixed, signature);
    assert_eq!(from_der, signature);
    println!(
        "定长编码 {} 字节，DER 编码 {} 字节，解码后签名相同",
        fixed.len(),
        der_bytes.len()
    );

    // 4. 改动原消息测试验签失败，各去掉一个字节测试解码失败。
    assert!(verifying_key.verify(b"Sample", &signature).is_err());
    assert!(Signature::from_slice(&fixed[..fixed.len() - 1]).is_err());
    assert!(Signature::from_der(&der_bytes[..der_bytes.len() - 1]).is_err());
    println!("篡改消息后验签失败，两种截断编码均被拒绝");
}

// 练习（先预测，再运行核对）
// 1. 用库为 RFC 6979 同一节的消息 test 签名，核对对应的 r 和 s，再比较 DER 长度。
// 2. 保留签名，使用 SigningKey::from_bytes 构造另一把测试密钥，观察换公钥验签的结果。
//
// 接口练习
// 用 VerifyingKey::to_encoded_point 分别输出压缩和未压缩公钥，比较两者的长度。
// 再用 VerifyingKey::from_sec1_bytes 解码，检查两种编码下恢复的公钥都能验签。
