// 第 C05b 课　曲线 ElGamal 加解密
// 运行：cargo run --example C05b_elgamal
// 前置：第 A10a 课的 G1 群运算和第 C05a 课的 Diffie–Hellman 共享点。
// 目标：用临时标量遮蔽曲线明文点，并用接收方私钥恢复它，再与库实现对照。
// 先想：使用错误私钥后得到 Ok，就能确认明文正确吗？
//
// 预期输出（不含 Cargo 提示）
// 发送方和接收方算出相同的共享点：true
// 手写密文与 arkworks 密文一致：true
// 手写解密和库解密均恢复明文点：true
// 改用另一个临时标量后密文不同：true
// 两份密文都恢复同一个明文点：true
// 换用另一私钥得到不同的明文点，解密仍返回 Ok

use ark_bls12_381::{Fr, G1Projective};
use ark_crypto_primitives::encryption::{
    AsymmetricEncryptionScheme,
    elgamal::{ElGamal, Parameters, Randomness, SecretKey},
};
use ark_ec::{CurveGroup, PrimeGroup};

fn main() {
    // 1. 私钥 x 是 Fr 中的标量，公钥 Y = [x]G 是 G1 中的点。
    // 明文 M 也是 G1 中的点，本课取 [11]G。私钥和临时标量均为公开的教学值。
    let generator = G1Projective::generator();
    let secret_scalar = Fr::from(7_u64);
    let public_key = generator * secret_scalar;
    let message = generator * Fr::from(11_u64);
    let first_randomness = Fr::from(3_u64);

    let first_ciphertext = encrypt_point(generator, public_key, message, first_randomness);
    let sender_shared = public_key * first_randomness;
    let receiver_shared = first_ciphertext.0 * secret_scalar;
    // C05a 的共享点等式在这里变成 [r]Y = [x]C₁。本例两边都等于 [21]G。
    assert_eq!(sender_shared, generator * Fr::from(21_u64));
    assert_eq!(sender_shared, receiver_shared);
    println!(
        "发送方和接收方算出相同的共享点：{}",
        sender_shared == receiver_shared
    );

    // 2. 库接口用仿射点表示明文、公钥和密文。传入相同的 G、Y、M 和 r，再逐点核对。
    // https://github.com/arkworks-rs/crypto-primitives/blob/3e85e65f38df14feee1c53310c3966d1063edd43/crypto-primitives/src/encryption/elgamal/mod.rs
    type LibraryElGamal = ElGamal<G1Projective>;
    let parameters = Parameters {
        generator: generator.into_affine(),
    };
    let public_key_affine = public_key.into_affine();
    let message_affine = message.into_affine();
    let library_ciphertext = LibraryElGamal::encrypt(
        &parameters,
        &public_key_affine,
        &message_affine,
        &Randomness(first_randomness),
    )
    .expect("用 arkworks 加密曲线点");
    let hand_ciphertext_affine = (
        first_ciphertext.0.into_affine(),
        first_ciphertext.1.into_affine(),
    );
    assert_eq!(hand_ciphertext_affine, library_ciphertext);
    println!(
        "手写密文与 arkworks 密文一致：{}",
        hand_ciphertext_affine == library_ciphertext
    );

    let first_recovered = decrypt_point(first_ciphertext, secret_scalar);
    let library_recovered =
        LibraryElGamal::decrypt(&parameters, &SecretKey(secret_scalar), &library_ciphertext)
            .expect("用 arkworks 解密曲线点");
    assert_eq!(first_recovered, message);
    assert_eq!(library_recovered, message_affine);
    println!(
        "手写解密和库解密均恢复明文点：{}",
        first_recovered == message && library_recovered == message_affine
    );

    // 3. 固定公钥和明文，改用另一个非零临时标量。实际加密时，每次都独立随机选取非零 r。
    let second_randomness = Fr::from(5_u64);
    let second_ciphertext = encrypt_point(generator, public_key, message, second_randomness);
    assert_ne!(first_ciphertext, second_ciphertext);
    println!(
        "改用另一个临时标量后密文不同：{}",
        first_ciphertext != second_ciphertext
    );

    let second_recovered = decrypt_point(second_ciphertext, secret_scalar);
    assert_eq!(second_recovered, message);
    println!(
        "两份密文都恢复同一个明文点：{}",
        first_recovered == second_recovered
    );

    // 4. 曲线 ElGamal 解密只做群运算。消息完整性需要额外的认证机制。
    let other_secret = SecretKey(Fr::from(8_u64));
    let wrong_key_output = LibraryElGamal::decrypt(&parameters, &other_secret, &library_ciphertext)
        .expect("曲线 ElGamal 仍返回解密得到的点");
    assert_ne!(wrong_key_output, message_affine);
    println!("换用另一私钥得到不同的明文点，解密仍返回 Ok");
}

fn encrypt_point(
    generator: G1Projective,
    public_key: G1Projective,
    message: G1Projective,
    randomness: Fr,
) -> (G1Projective, G1Projective) {
    // 发送方计算 C₁ = [r]G 和 C₂ = M + [r]Y。
    (generator * randomness, message + public_key * randomness)
}

fn decrypt_point(ciphertext: (G1Projective, G1Projective), secret_scalar: Fr) -> G1Projective {
    let (first, second) = ciphertext;
    // 接收方算出 [x]C₁，再做 C₂ − [x]C₁。
    second - first * secret_scalar
}

// 练习（先预测，再运行核对）
// 1. 先手算两份密文的第二个点分别是 G 的多少倍，再用标量乘法验证。
// 2. 手算把私钥标量从 7 换成 8 后得到的点，再用标量乘法核对 wrong_key_output。
//
// 接口练习
// 将第二个临时标量传给 LibraryElGamal::encrypt，再逐点与第二份手写密文核对。
//
// 第 C05c 课用密钥封装派生 AEAD 密钥，再对字节消息做认证加密。
