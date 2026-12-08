// 第 A11 课 双线性配对
// 在仓库根目录运行 cargo run --quiet --example A11_pairing
// 前置知识是第 A10a 课的曲线群和标量乘法。
// 学习目标是区分 G1、G2 和目标群 GT，并用 BLS12-381 的生成元验证配对的双线性。
//
// 预期输出（不含 Cargo 提示）
// 生成元配对等于 GT 单位元 = false
// e(3P, Q) 等于 e(P, 3Q) = true
// e(3P, Q) 等于 e(P, Q) 的 3 次幂 = true
// e(0, Q) 等于 GT 单位元 = true
// e(3P, Q) 等于 e(P, 4Q) = false

use ark_bls12_381::{Bls12_381, Fr, G1Projective, G2Projective};
use ark_ec::{
    PrimeGroup,
    pairing::{Pairing, PairingOutput},
};
use ark_ff::AdditiveGroup;

fn main() {
    // 1. 配对 e 依次接收 G1 中的点 P 和 G2 中的点 Q，返回 GT 中的元素。
    // 两个输入群共享标量域 Fr。用各自的生成元可观察到非退化性，配对值不是 GT 的单位元。
    let p = G1Projective::generator();
    let q = G2Projective::generator();
    let base_pairing = Bls12_381::pairing(p, q);
    let target_identity = PairingOutput::<Bls12_381>::ZERO;
    assert_ne!(base_pairing, target_identity);
    println!(
        "生成元配对等于 GT 单位元 = {}",
        base_pairing == target_identity
    );

    // 2. 把相同的标量 a 分别乘到第一个或第二个输入，算得相同的配对值。
    let a = Fr::from(3_u64);
    let scaled_g1 = Bls12_381::pairing(p * a, q);
    let scaled_g2 = Bls12_381::pairing(p, q * a);
    assert_eq!(scaled_g1, scaled_g2);
    println!("e({a}P, Q) 等于 e(P, {a}Q) = {}", scaled_g1 == scaled_g2);

    // 3. 数学上把 GT 写成乘法群。PairingOutput 的 API 使用加法记号，
    // `+` 对应乘法群的乘积，乘标量 `* a` 对应 a 次幂，`ZERO` 对应乘法单位元 1。
    let target_power = base_pairing * a;
    assert_eq!(scaled_g1, target_power);
    println!(
        "e({a}P, Q) 等于 e(P, Q) 的 {a} 次幂 = {}",
        scaled_g1 == target_power
    );

    // 4. 把 G1 的单位元作为第一个输入，配对值是 GT 的单位元。
    let zero_pairing = Bls12_381::pairing(G1Projective::ZERO, q);
    assert_eq!(zero_pairing, target_identity);
    println!(
        "e(0, Q) 等于 GT 单位元 = {}",
        zero_pairing == target_identity
    );

    // 只把右边的标量改成 4，两个配对值便不同。
    let different_scalar = Fr::from(4_u64);
    let different_pairing = Bls12_381::pairing(p, q * different_scalar);
    assert_ne!(scaled_g1, different_pairing);
    println!(
        "e({a}P, Q) 等于 e(P, {different_scalar}Q) = {}",
        scaled_g1 == different_pairing
    );

    // 易错点。下面的参数顺序会导致编译失败，第一项必须来自 G1，第二项必须来自 G2。
    // let _wrong_order = Bls12_381::pairing(q, p);
}

// 练习（先写下预期，再运行核对）
// 1. 同时缩放两个输入，例如用 a = 3、b = 5 验证 e(aP, bQ) = e(P, Q)^(ab)。
// 2. 把第二个输入改成 G2Projective::ZERO，验证 e(P, 0) 等于 GT 的单位元。
// 3. 用 base_pairing + base_pairing 核对 e(2P, Q)，说明 Rust 的加号在 GT 中表示的运算。
