// 第 C02b 课　密钥派生（HKDF）
// 运行：cargo run --example C02b_hkdf
// 前置：第 C02a 课的 HMAC-SHA-256，以及 Rust 的切片和 Result。
// 目标：区分 Extract 和 Expand，用测试向量核对两步的输出，再用 info 区分密钥用途。
// 先想：固定 PRK 和 info，扩展出更长的密钥时原来的前缀会变吗？
//
// 预期输出（不含 Cargo 提示）
// Extract（PRK）= 077709362c2e32df0ddc3f0dc47bba6390b6c73bb50f9c3122ec844ad7c2b3e5
// Expand（OKM）= 3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865
// 32 字节输出等于 42 字节输出的前缀：true
// 加密密钥与认证密钥不同：true

#[path = "../shared/hex.rs"]
mod hex;

use hex::to_hex;
use hkdf::Hkdf;
use sha2::Sha256;

// RFC 5869 附录 A.1 的 HKDF-SHA-256 测试向量。
// https://www.rfc-editor.org/rfc/rfc5869.html#appendix-A.1
const EXPECTED_PRK: &str = "077709362c2e32df0ddc3f0dc47bba6390b6c73bb50f9c3122ec844ad7c2b3e5";
const EXPECTED_OKM: &str =
    "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865";

fn main() {
    let ikm = [0x0b; 22];
    let salt = [
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c,
    ];
    let info = [0xf0, 0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9];

    // 1. Extract 用 salt 作为 HMAC 的密钥，对输入密钥材料 IKM 计算出 PRK。
    // salt 可以公开。传入 None 时，HKDF-SHA-256 使用 32 个零字节作为默认盐。
    // 此处打印的是公开向量的值。实际输入应含足够的秘密熵，例如协商得到的共享秘密。
    let (prk, hkdf) = Hkdf::<Sha256>::extract(Some(&salt), &ikm);
    let prk_hex = to_hex(&prk);
    assert_eq!(prk_hex, EXPECTED_PRK);
    println!("Extract（PRK）= {prk_hex}");

    // 2. Expand 用 PRK 和上下文 info 生成输出密钥材料 OKM。
    // 输出长度由调用方给出的缓冲区决定。这里按测试向量请求 42 字节。
    let mut okm = [0; 42];
    hkdf.expand(&info, &mut okm)
        .expect("42 字节在输出长度范围内");
    let okm_hex = to_hex(&okm);
    assert_eq!(okm_hex, EXPECTED_OKM);
    println!("Expand（OKM）= {okm_hex}");

    // 相同 PRK 和 info 产生同一串派生字节。只缩短输出长度会得到原输出的前缀。
    let mut prefix = [0_u8; 32];
    hkdf.expand(&info, &mut prefix)
        .expect("32 字节在输出长度范围内");
    let same_prefix = prefix == okm[..prefix.len()];
    assert!(same_prefix);
    println!("32 字节输出等于 42 字节输出的前缀：{same_prefix}");

    // 3. 复用上一步的 HKDF 对象，所以 IKM、salt 和 PRK 都相同。
    // 两次扩展请求同样的长度，用公开的 info 标签绑定协议版本和密钥用途。
    let mut encryption_key = [0; 32];
    let mut authentication_key = [0; 32];
    hkdf.expand(b"rust-arkworks:v1:encryption", &mut encryption_key)
        .expect("32 字节在输出长度范围内");
    hkdf.expand(b"rust-arkworks:v1:authentication", &mut authentication_key)
        .expect("32 字节在输出长度范围内");
    let different_keys = encryption_key != authentication_key;
    assert!(different_keys);
    println!("加密密钥与认证密钥不同：{different_keys}");
}

// 练习（先预测，再运行核对）
// 1. 把认证密钥的 info 改成加密密钥使用的标签，预测两次扩展结果是否相同。
// 2. 只改变 salt，再比较 PRK 和两把用途密钥是否改变。
//
// 接口练习
// 只需要 OKM 时，用 Hkdf::<Sha256>::new 创建对象，再用同样的 info 比较扩展结果。
// 分别申请 255 × 32 和 255 × 32 + 1 字节的输出，比较 expand 在长度边界上的结果。
//
// 第 C05a 课会把密钥协商得到的共享秘密用作 IKM。
