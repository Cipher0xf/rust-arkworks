// 第 C03c 课　认证加密（AES-GCM 与 ChaCha20-Poly1305）
// 在仓库根目录运行 cargo run --example C03c_aead
// 前置知识是第 C03a 课的 AES-CTR、第 C03b 课的 ChaCha20，以及 Rust 的 Result。
// 学习目标是区分密钥、nonce、关联数据和认证标签，并检查密文、标签或 AAD 被改动时的结果。
//
// 预期输出（不含 Cargo 提示）
// AES-128-GCM 认证标签 = f07c2528eea2fca1211f905e1b6a881b
// ChaCha20-Poly1305 认证标签 = 1ae10b594f09e26a7e902ecbd0600691
// 两种 AEAD 均符合测试向量，并恢复原明文
// 分别改动密文、标签、AAD 或 nonce，两种 AEAD 均拒绝

use aes_gcm::{
    Aes128Gcm,
    aead::{Aead, KeyInit, Nonce, Payload},
};
use chacha20poly1305::ChaCha20Poly1305;

fn main() {
    // 1. AES-128-GCM 使用 16 字节密钥。以下输入来自 NIST 的 GCM-AES128 示例 5。
    // https://csrc.nist.gov/CSRC/media/Projects/Cryptographic-Standards-and-Guidelines/documents/examples/AES_GCM.pdf#page=7
    let aes_key = [
        0xfe, 0xff, 0xe9, 0x92, 0x86, 0x65, 0x73, 0x1c, 0x6d, 0x6a, 0x8f, 0x94, 0x67, 0x30, 0x83,
        0x08,
    ];
    let aes_nonce = [
        0xca, 0xfe, 0xba, 0xbe, 0xfa, 0xce, 0xdb, 0xad, 0xde, 0xca, 0xf8, 0x88,
    ];
    let aes_aad = [
        0x3a, 0xd7, 0x7b, 0xb4, 0x0d, 0x7a, 0x36, 0x60, 0xa8, 0x9e, 0xca, 0xf3, 0x24, 0x66, 0xef,
        0x97, 0xf5, 0xd3, 0xd5, 0x85,
    ];
    let aes_plaintext = [
        0xd9, 0x31, 0x32, 0x25, 0xf8, 0x84, 0x06, 0xe5, 0xa5, 0x59, 0x09, 0xc5, 0xaf, 0xf5, 0x26,
        0x9a, 0x86, 0xa7, 0xa9, 0x53, 0x15, 0x34, 0xf7, 0xda, 0x2e, 0x4c, 0x30, 0x3d, 0x8a, 0x31,
        0x8a, 0x72, 0x1c, 0x3c, 0x0c, 0x95, 0x95, 0x68, 0x09, 0x53, 0x2f, 0xcf, 0x0e, 0x24, 0x49,
        0xa6, 0xb5, 0x25, 0xb1, 0x6a, 0xed, 0xf5, 0xaa, 0x0d, 0xe6, 0x57, 0xba, 0x63, 0x7b, 0x39,
    ];
    let aes = Aes128Gcm::new((&aes_key).into());
    let aes_tag = check_aead_vector(
        &aes,
        (&aes_nonce).into(),
        &aes_plaintext,
        &aes_aad,
        concat!(
            "42831ec2217774244b7221b784d0d49c",
            "e3aa212f2c02a4e035c17e2329aca12e",
            "21d514b25466931c7d8f6a5aac84aa05",
            "1ba30b396a0aac973d58e091",
            "f07c2528eea2fca1211f905e1b6a881b",
        ),
    );
    println!("AES-128-GCM 认证标签 = {aes_tag}");

    // 2. ChaCha20-Poly1305 使用 32 字节密钥。以下输入来自 RFC 8439 §2.8.2。
    // https://www.rfc-editor.org/rfc/rfc8439.html#section-2.8.2
    let chacha_key: [u8; 32] = std::array::from_fn(|index| 0x80 + index as u8);
    let chacha_nonce = [
        0x07, 0x00, 0x00, 0x00, 0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47,
    ];
    let chacha_aad = [
        0x50, 0x51, 0x52, 0x53, 0xc0, 0xc1, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7,
    ];
    let chacha_plaintext = b"Ladies and Gentlemen of the class of '99: If I could offer you only \
        one tip for the future, sunscreen would be it.";
    let chacha = ChaCha20Poly1305::new((&chacha_key).into());
    let chacha_tag = check_aead_vector(
        &chacha,
        (&chacha_nonce).into(),
        chacha_plaintext,
        &chacha_aad,
        concat!(
            "d31a8d34648e60db7b86afbc53ef7ec2",
            "a4aded51296e08fea9e2b5a736ee62d6",
            "3dbea45e8ca9671282fafb69da92728b",
            "1a71de0a9e060b2905d6a5b67ecd3b36",
            "92ddbd7f2d778b8c9803aee328091b58",
            "fab324e4fad675945585808b4831d7bc",
            "3ff4def08e4b7a9de576d26586cec64b",
            "6116",
            "1ae10b594f09e26a7e902ecbd0600691",
        ),
    );
    println!("ChaCha20-Poly1305 认证标签 = {chacha_tag}");
    println!("两种 AEAD 均符合测试向量，并恢复原明文");
    println!("分别改动密文、标签、AAD 或 nonce，两种 AEAD 均拒绝");
}

fn check_aead_vector<C: Aead>(
    cipher: &C,
    nonce: &Nonce<C>,
    plaintext: &[u8],
    aad: &[u8],
    expected_hex: &str,
) -> String {
    // 3. 两个库提供相同的 Aead 接口。Payload 分开传入要加密的明文和保持明文的 AAD。
    // 协议可以把收发双方都要读取的消息头用作 AAD，由认证标签保护消息头的完整性。
    // nonce 可以公开。对同一密钥，每次加密使用不同的 nonce。此处每组向量只加密一次。
    let payload = Payload {
        msg: plaintext,
        aad,
    };
    let sealed = cipher.encrypt(nonce, payload).expect("加密公开测试向量");
    assert_eq!(nonce.len(), 12);
    assert_eq!(sealed.len(), plaintext.len() + 16);
    assert_eq!(to_hex(&sealed), expected_hex);

    // 这两个实现的 encrypt 将 16 字节标签附加在密文末尾。AAD 由接收方另外提供。
    let tag_start = plaintext.len();
    let opened = cipher
        .decrypt(nonce, Payload { msg: &sealed, aad })
        .expect("验证通过后恢复明文");
    assert_eq!(opened, plaintext);

    // 4. 两组向量都含有密文与 AAD。每次只改一个解密输入，其余输入取原值。
    // 认证失败时，decrypt 返回 Err。
    let mut changed_ciphertext = sealed.clone();
    changed_ciphertext[0] ^= 1;
    assert!(
        cipher
            .decrypt(
                nonce,
                Payload {
                    msg: &changed_ciphertext,
                    aad
                }
            )
            .is_err()
    );

    let mut changed_tag = sealed.clone();
    changed_tag[tag_start] ^= 1;
    assert!(
        cipher
            .decrypt(
                nonce,
                Payload {
                    msg: &changed_tag,
                    aad
                }
            )
            .is_err()
    );

    let mut changed_aad = aad.to_vec();
    changed_aad[0] ^= 1;
    assert!(
        cipher
            .decrypt(
                nonce,
                Payload {
                    msg: &sealed,
                    aad: &changed_aad
                }
            )
            .is_err()
    );

    let mut changed_nonce = nonce.clone();
    changed_nonce[0] ^= 1;
    assert!(
        cipher
            .decrypt(&changed_nonce, Payload { msg: &sealed, aad })
            .is_err()
    );

    to_hex(&sealed[tag_start..])
}

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

// 练习（先预测，再运行核对）
// 1. 把解密时的 AAD 改成空切片，观察验证结果。
// 2. 只截掉加密输出最后一个字节，再把完整的 nonce 和 AAD 交给 decrypt。
//
// 接口练习
// 导入 aes_gcm::aead::AeadInPlace，并给 C 补上 AeadInPlace 约束。
// 将明文复制到可变缓冲区，用 encrypt_in_place_detached 代替 encrypt。
// 先分别核对缓冲区中的密文和返回的标签，再把标签附在密文后做解密检查。
