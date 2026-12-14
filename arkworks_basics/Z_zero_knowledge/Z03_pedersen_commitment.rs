// 第 Z03 课　Pedersen 承诺
// 运行：cargo run --example Z03_pedersen_commitment
// 前置：第 A10a 课的 G1 群运算、第 Z01 课的随机标量和第 Z02 课的承诺与打开。
// 目标：计算 C = mG + rH，核对打开结果和承诺的加法同态性。
// 先想：两份承诺的消息相同，盲因子不同。把两份承诺相加后，该用什么值打开？
//
// 预期输出（不含 Cargo 提示）
// 公开参数：双方导出相同的非零点 H
// 同一消息 3，两个不同的盲因子产生不同的承诺
// 两份承诺均可打开，交换盲因子后验证失败
// 承诺相加后，用消息 6 和盲因子之和打开成功

use ark_bls12_381::{Fr, G1Projective, g1};
use ark_ec::{
    AffineRepr, PrimeGroup,
    hashing::{HashToCurve, curve_maps::wb::WBMap, map_to_curve_hasher::MapToCurveBasedHasher},
};
use ark_ff::{UniformRand, Zero, field_hashers::DefaultFieldHasher};
use rand::rngs::OsRng;
use sha2::Sha256;

fn main() {
    // 1. G 是库提供的生成元。双方按同一公开规则导出另一个生成元 H。
    let h = blinding_generator();
    let verifier_h = blinding_generator();
    assert_eq!(h, verifier_h);
    assert!(!h.is_zero());
    assert_ne!(h, G1Projective::generator());
    println!("公开参数：双方导出相同的非零点 H");

    // 2. 单次承诺的盲因子在整个 Fr 上采样。为确保对照实验的输入不同，遇到重复就重抽。
    let message = Fr::from(3);
    let mut rng = OsRng;
    let r1 = Fr::rand(&mut rng);
    let mut r2 = Fr::rand(&mut rng);
    while r1 == r2 {
        r2 = Fr::rand(&mut rng);
    }
    let first = commit(h, message, r1);
    let second = commit(h, message, r2);
    assert_ne!(first, second);
    println!("同一消息 3，两个不同的盲因子产生不同的承诺");

    // 3. 接收方用自己的 H 重算。打开时必须提供与该承诺对应的 (m, r)。
    assert_eq!(first, commit(verifier_h, message, r1));
    assert_eq!(second, commit(verifier_h, message, r2));
    assert_ne!(first, commit(verifier_h, message, r2));
    assert_ne!(second, commit(verifier_h, message, r1));
    println!("两份承诺均可打开，交换盲因子后验证失败");

    // 4. 左边只需要两个公开的点。右边先把消息和盲因子分别相加，再做一次承诺。
    // (m₁G + r₁H) + (m₂G + r₂H) = (m₁ + m₂)G + (r₁ + r₂)H。
    let sum = first + second;
    let total = message + message;
    assert_eq!(total, Fr::from(6));
    assert_eq!(sum, commit(verifier_h, total, r1 + r2));
    println!("承诺相加后，用消息 {total} 和盲因子之和打开成功");
}

fn commit(h: G1Projective, message: Fr, blinding: Fr) -> G1Projective {
    G1Projective::generator() * message + h * blinding
}

// G1 是素数阶循环群，必然存在 H = aG。绑定性要求没有人知道这个离散对数 a。
// 若把公开的哈希值直接当作 a 再乘 G，就公开了这层关系。这里直接哈希到曲线。
// 检查 H 非零且与 G 不同只排除简单错误，无法用断言证明离散对数未知。
fn blinding_generator() -> G1Projective {
    type Hasher =
        MapToCurveBasedHasher<G1Projective, DefaultFieldHasher<Sha256, 128>, WBMap<g1::Config>>;
    let hasher =
        Hasher::new(b"rust-arkworks/Z03/Pedersen/BLS12381G1/v1").expect("初始化 G1 哈希映射");
    hasher.hash(b"H").expect("导出盲因子生成元").into_group()
}

// 对固定消息，均匀的 r 使 rH 均匀覆盖 G1，再加上 mG 只会重新排列这些点。
// 这解释了隐藏性。绑定性则依赖计算两个生成元之间离散对数的困难性。
//
// 练习
// 1. 第二条消息改为 4。先手算新的总和，再更新对照断言。
// 2. 保持同一组参数，验证 first − second 对应消息之差和盲因子之差。
//
// 接口练习
// 复习 A10b。用 normalize_batch 和 msm 对两个基点 G、H 计算同一份承诺，和 commit 比较。
