// 第 C05c 课　公钥混合加密（HPKE）
// 在仓库根目录运行 cargo run --example C05c_hpke
// 前置知识是第 C02b 课的 HKDF、第 C03c 课的 AEAD 和第 C05a 课的 X25519。
// 学习目标是用 HPKE 基础模式建立收发上下文，区分应用上下文 info 与每条消息的 AAD。
//
// 预期输出（不含 Cargo 提示）
// 套件：DHKEM(X25519, HKDF-SHA256) / HKDF-SHA256 / ChaCha20-Poly1305
// RFC 9180 的两条密文按顺序解密成功，乱序被拒绝
// 封装值长度：32 字节
// 对应私钥恢复原明文：true
// 错误私钥、改动 AAD 或不同 info 均导致解密失败

use hpke::{
    Deserializable, HpkeError, Kem, OpModeR, OpModeS, Serializable,
    aead::{AeadCtxR, ChaCha20Poly1305},
    kdf::HkdfSha256,
    kem::X25519HkdfSha256,
    setup_receiver, setup_sender,
};
use rand::rngs::OsRng;

type HybridKem = X25519HkdfSha256;
type ReceiverContext = AeadCtxR<ChaCha20Poly1305, HkdfSha256, HybridKem>;

fn main() {
    println!("套件：DHKEM(X25519, HKDF-SHA256) / HKDF-SHA256 / ChaCha20-Poly1305");

    // 1. 先用 RFC 的公开向量检查接收端，便于与独立实现核对。
    check_rfc_vector();
    println!("RFC 9180 的两条密文按顺序解密成功，乱序被拒绝");

    // 2. 接收方生成密钥对，发送方通过可信途径取得接收方公钥。
    // 基础模式的发送方身份由应用另行认证。
    let mut rng = OsRng;
    let (receiver_secret, receiver_public) = HybridKem::gen_keypair(&mut rng);
    let info = b"rust-arkworks:c05c:v1";
    let aad = b"type=lesson-note";
    let plaintext = b"hello from HPKE";

    // setup_sender 用随机临时密钥执行 KEM，并用 KDF 建立发送上下文。
    // info 参与密钥和基础 nonce 的派生。seal 使用当前序号计算 AEAD nonce，并认证 AAD。
    let (encapped_key, mut sender) = setup_sender::<ChaCha20Poly1305, HkdfSha256, HybridKem, _>(
        &OpModeS::Base,
        &receiver_public,
        info,
        &mut rng,
    )
    .expect("建立 HPKE 发送上下文");
    let ciphertext = sender.seal(plaintext, aad).expect("加密消息并生成认证标签");
    let encapped_bytes = encapped_key.to_bytes();
    assert_eq!(encapped_bytes.len(), 32);
    assert_eq!(ciphertext.len(), plaintext.len() + 16);
    println!("封装值长度：{} 字节", encapped_bytes.len());

    // 3. 发送方传输封装值和带标签的密文。接收方用自己的私钥解封，再用同样的 info 和 AAD 解密。
    let recovered = open_first_message(&receiver_secret, &encapped_bytes, info, aad, &ciphertext)
        .expect("认证通过并恢复消息");
    let matches_plaintext = recovered == plaintext;
    assert!(matches_plaintext);
    println!("对应私钥恢复原明文：{matches_plaintext}");

    // 4. 每次只改一个输入。每次都重建接收上下文，从同一个序号 0 开始核对。
    let (other_secret, _) = HybridKem::gen_keypair(&mut rng);
    assert!(open_first_message(&other_secret, &encapped_bytes, info, aad, &ciphertext).is_err());
    assert!(
        open_first_message(
            &receiver_secret,
            &encapped_bytes,
            info,
            b"type=other",
            &ciphertext,
        )
        .is_err()
    );
    assert!(
        open_first_message(
            &receiver_secret,
            &encapped_bytes,
            b"rust-arkworks:c05c:v2",
            aad,
            &ciphertext,
        )
        .is_err()
    );
    println!("错误私钥、改动 AAD 或不同 info 均导致解密失败");
}

fn open_first_message(
    receiver_secret: &<HybridKem as Kem>::PrivateKey,
    encapped_bytes: &[u8],
    info: &[u8],
    aad: &[u8],
    ciphertext: &[u8],
) -> Result<Vec<u8>, HpkeError> {
    receiver_at_start(receiver_secret, encapped_bytes, info)?.open(ciphertext, aad)
}

fn receiver_at_start(
    receiver_secret: &<HybridKem as Kem>::PrivateKey,
    encapped_bytes: &[u8],
    info: &[u8],
) -> Result<ReceiverContext, HpkeError> {
    let encapped_key = <HybridKem as Kem>::EncappedKey::from_bytes(encapped_bytes)?;
    setup_receiver::<ChaCha20Poly1305, HkdfSha256, HybridKem>(
        &OpModeR::Base,
        receiver_secret,
        &encapped_key,
        info,
    )
}

fn check_rfc_vector() {
    // RFC 9180 A.2.1 的 Base 模式。用公开的 skRm 和 enc 解封后，按序打开前两条密文。
    // https://www.rfc-editor.org/rfc/rfc9180.html#appendix-A.2.1.1
    let secret_bytes = [
        0x80, 0x57, 0x99, 0x1e, 0xef, 0x8f, 0x1f, 0x1a, 0xf1, 0x8f, 0x4a, 0x94, 0x91, 0xd1, 0x6a,
        0x1c, 0xe3, 0x33, 0xf6, 0x95, 0xd4, 0xdb, 0x8e, 0x38, 0xda, 0x75, 0x97, 0x5c, 0x44, 0x78,
        0xe0, 0xfb,
    ];
    let encapped_bytes = [
        0x1a, 0xfa, 0x08, 0xd3, 0xde, 0xc0, 0x47, 0xa6, 0x43, 0x88, 0x51, 0x63, 0xf1, 0x18, 0x04,
        0x76, 0xfa, 0x7d, 0xdb, 0x54, 0xc6, 0xa8, 0x02, 0x9e, 0xa3, 0x3f, 0x95, 0x79, 0x6b, 0xf2,
        0xac, 0x4a,
    ];
    let ciphertext_0 = [
        0x1c, 0x52, 0x50, 0xd8, 0x03, 0x4e, 0xc2, 0xb7, 0x84, 0xba, 0x2c, 0xfd, 0x69, 0xdb, 0xdb,
        0x8a, 0xf4, 0x06, 0xcf, 0xe3, 0xff, 0x93, 0x8e, 0x13, 0x1f, 0x0d, 0xef, 0x8c, 0x8b, 0x60,
        0xb4, 0xdb, 0x21, 0x99, 0x3c, 0x62, 0xce, 0x81, 0x88, 0x3d, 0x2d, 0xd1, 0xb5, 0x1a, 0x28,
    ];
    let ciphertext_1 = [
        0x6b, 0x53, 0xc0, 0x51, 0xe4, 0x19, 0x9c, 0x51, 0x8d, 0xe7, 0x95, 0x94, 0xe1, 0xc4, 0xab,
        0x18, 0xb9, 0x6f, 0x08, 0x15, 0x49, 0xd4, 0x5c, 0xe0, 0x15, 0xbe, 0x00, 0x20, 0x90, 0xbb,
        0x11, 0x9e, 0x85, 0x28, 0x53, 0x37, 0xcc, 0x95, 0xba, 0x5f, 0x59, 0x99, 0x2d, 0xc9, 0x8c,
    ];
    let receiver_secret =
        <HybridKem as Kem>::PrivateKey::from_bytes(&secret_bytes).expect("解析 RFC 9180 测试私钥");
    let mut receiver =
        receiver_at_start(&receiver_secret, &encapped_bytes, b"Ode on a Grecian Urn")
            .expect("解封 RFC 9180 的封装值");

    // 新上下文从序号 0 开始。失败时序号停在原位，成功后推进到下一条。
    assert_eq!(
        receiver.open(&ciphertext_1, b"Count-1"),
        Err(HpkeError::OpenError)
    );
    let plaintext = b"Beauty is truth, truth beauty";
    assert_eq!(
        receiver
            .open(&ciphertext_0, b"Count-0")
            .expect("解密序号 0"),
        plaintext
    );
    assert_eq!(
        receiver
            .open(&ciphertext_1, b"Count-1")
            .expect("解密序号 1"),
        plaintext
    );
}

// 练习（先预测，再运行核对）
// 1. 截掉封装值最后一个字节，观察错误出现于 from_bytes、setup_receiver 还是 open。
// 2. 用同一个发送上下文 seal 两条消息。接收方保留同一个接收上下文，按发送顺序 open 两次。
//
// 接口练习
// 在新建发送上下文的第一次加密中，用 seal_in_place_detached 替换 seal，观察密文与单独返回的标签。
// 用新建接收上下文的 open_in_place_detached 接收密文缓冲区、AAD 和标签，核对缓冲区恢复的明文。
