// 第 C04 课　公钥加密（教科书 RSA 与 RSA-OAEP）
// 运行：cargo run --example C04_rsa_oaep
// 前置：第 A01 课的模幂与模逆、第 A02a、A02b 课的素数与欧拉函数，以及第 C01a 课的 SHA-256。
// 目标：用小整数推导 RSA 公私钥指数，再调用库接口处理带 OAEP 编码的字节消息。
// 先想：同一把 2048 位 RSA 密钥能否用 OAEP 和 SHA-256 加密 191 字节？
//
// 预期输出（不含 Cargo 提示）
// 教科书 RSA：n = 3233，φ(n) = 3120，e = 17，d = 2753
// 整数加解密：65 → 2790 → 65
// RSA-OAEP 公钥加密、私钥解密往返成功
// 更换私钥后，解密被拒绝
// 2048 位 RSA-OAEP/SHA-256：190 字节可往返，191 字节被拒绝

#[path = "../shared/modular.rs"]
mod modular;

use modular::modular_pow;
use num_bigint::BigUint;
use num_integer::Integer;
use rand::rngs::OsRng;
use rsa::{Oaep, RsaPrivateKey, RsaPublicKey, errors::Error, traits::PublicKeyParts};
use sha2::{Digest, Sha256};

fn main() {
    // 1. 用两个小素数演示密钥关系。对互异的素数 p 和 q，φ(pq) = (p − 1)(q − 1)。
    let (p, q) = (61_u64, 53_u64);
    let n = p * q;
    let phi = (p - 1) * (q - 1);
    let e = 17_u64;

    // 选与 φ(n) 互素的 e，用扩展 GCD 求 e 的 Bézout 系数，再取它的非负剩余作为 d。
    // 公钥使用 (n, e)，私钥的模幂使用 (n, d)。
    let bezout = (e as i64).extended_gcd(&(phi as i64));
    assert_eq!(bezout.gcd, 1);
    let d = bezout.x.rem_euclid(phi as i64) as u64;
    assert_eq!((n, phi, e, d), (3233, 3120, 17, 2753));
    assert_eq!(e * d % phi, 1);
    println!("教科书 RSA：n = {n}，φ(n) = {phi}，e = {e}，d = {d}");

    // 2. 教科书例子的输入是小于 n 的非负整数。先算 m^e mod n，再算 c^d mod n。
    let message = 65_u64;
    let ciphertext = modular_pow(message, e, n).expect("n 非零");
    let recovered = modular_pow(ciphertext, d, n).expect("n 非零");
    assert_eq!(ciphertext, 2790);
    assert_eq!(recovered, message);

    // 库对照。用相同的模数、指数和底数，分别核对加密和解密的模幂。
    let modulus = BigUint::from(n);
    assert_eq!(
        BigUint::from(message).modpow(&BigUint::from(e), &modulus),
        BigUint::from(ciphertext)
    );
    assert_eq!(
        BigUint::from(ciphertext).modpow(&BigUint::from(d), &modulus),
        BigUint::from(recovered)
    );
    println!("整数加解密：{message} → {ciphertext} → {recovered}");

    // 3. 用系统随机源生成独立的教学密钥。OAEP 将字节消息和随机种子编码后交给 RSA。
    // Oaep::new::<Sha256>() 为 OAEP 和 MGF1 都选择 SHA-256。
    // https://www.rfc-editor.org/rfc/rfc8017.html#section-7.1
    // rsa 0.9 的已知时序侧信道见 RUSTSEC-2023-0071。本例仅在本地使用临时教学密钥。
    // https://rustsec.org/advisories/RUSTSEC-2023-0071.html
    let mut rng = OsRng;
    let key_bits = 2048;
    let private_key = RsaPrivateKey::new(&mut rng, key_bits).expect("生成 RSA 教学密钥");
    let public_key = RsaPublicKey::from(&private_key);
    let message = b"RSA-OAEP demo";
    let ciphertext = public_key
        .encrypt(&mut rng, Oaep::new::<Sha256>(), message)
        .expect("用接收方公钥加密短消息");
    assert_eq!(ciphertext.len(), public_key.size());
    let recovered = private_key
        .decrypt_blinded(&mut rng, Oaep::new::<Sha256>(), &ciphertext)
        .expect("用接收方私钥恢复消息");
    assert_eq!(recovered, message);
    println!("RSA-OAEP 公钥加密、私钥解密往返成功");

    let other_key = RsaPrivateKey::new(&mut rng, key_bits).expect("生成另一把 RSA 教学密钥");
    assert!(
        other_key
            .decrypt_blinded(&mut rng, Oaep::new::<Sha256>(), &ciphertext)
            .is_err()
    );
    println!("更换私钥后，解密被拒绝");

    // 4. OAEP 明文最多有 k − 2 × hLen − 2 字节，k 是模数的字节长度。
    let hash_len = <Sha256 as Digest>::output_size();
    let max_len = public_key.size() - 2 * hash_len - 2;
    assert_eq!(max_len, 190);
    let at_limit = vec![0_u8; max_len];
    let too_long = vec![0_u8; max_len + 1];
    let at_limit_ciphertext = public_key
        .encrypt(&mut rng, Oaep::new::<Sha256>(), &at_limit)
        .expect("加密恰好达到长度上限的消息");
    let at_limit_recovered = private_key
        .decrypt_blinded(&mut rng, Oaep::new::<Sha256>(), &at_limit_ciphertext)
        .expect("解密恰好达到长度上限的消息");
    assert_eq!(at_limit_recovered, at_limit);
    assert!(matches!(
        public_key.encrypt(&mut rng, Oaep::new::<Sha256>(), &too_long),
        Err(Error::MessageTooLong)
    ));
    println!(
        "{key_bits} 位 RSA-OAEP/SHA-256：{max_len} 字节可往返，{} 字节被拒绝",
        too_long.len()
    );
}

// 练习（先预测，再运行核对）
// 1. 将整数消息改成 p 的倍数。先按模 p 和模 q 检查恢复值，再用 CRT 解释结果。
// 2. 用同一把公钥将短消息加密两次，比较密文并分别解密，观察 OAEP 随机种子的作用。
//
// 接口练习
// 用 Oaep::new_with_label::<Sha256, _> 分别构造加密与解密参数。
// 保留同一份密文，用相同的标签恢复原文，再换一个解密标签，核对 decrypt_blinded 返回 Err。
