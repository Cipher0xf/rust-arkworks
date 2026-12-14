// 第 Z10 课　KZG 多项式承诺
// 运行：cargo run --example Z10_kzg_commitment
// 前置：第 A10b 课的多标量乘法、第 A11 课的配对、第 Z09 课的商与余式。
// 目标：用 MarlinKZG10 承诺一个多项式，在一个点开启，并让验证者只凭公开材料核对求值。
// 先想：二次多项式有三个系数。承诺时需要参考串中的几个 G1 点？
//
// 预期输出（不含 Cargo 提示）
// SRS 最大次数 4，承诺密钥支持到 2 次
// 用 3 个 G1 点做多标量乘法，结果与承诺一致
// z = 3，v = 16，配对等式：true，库验证：true
// z = 3，v = 17，配对等式：false，库验证：false

use ark_bls12_381::{Bls12_381, Fr, G1Projective};
use ark_crypto_primitives::sponge::{
    CryptographicSponge,
    poseidon::{PoseidonConfig, PoseidonSponge, find_poseidon_ark_and_mds},
};
use ark_ec::{AffineRepr, CurveGroup, VariableBaseMSM, pairing::Pairing};
use ark_ff::{Field, PrimeField};
use ark_poly::{DenseUVPolynomial, univariate::DensePolynomial};
use ark_poly_commit::{
    Error, LabeledPolynomial, PCCommitterKey, PCUniversalParams, PolynomialCommitment,
    marlin_pc::{Commitment, MarlinKZG10},
};
use ark_serialize::CanonicalSerialize;
use rand::rngs::OsRng;

type Poly = DensePolynomial<Fr>;
type Kzg = MarlinKZG10<Bls12_381, Poly>;

fn main() -> Result<(), Error> {
    // 1. 仅在本地模拟可信设置。结构化参考串（SRS）含 G、τG、τ²G 等点。
    // trim 选出所需范围。这里不启用隐藏，也不要求另证某个更小的次数上界。
    let srs = Kzg::setup(4, None, &mut OsRng)?;
    let (ck, vk) = Kzg::trim(&srs, 2, 0, None)?;
    assert!(matches!(
        Kzg::trim(&srs, 5, 0, None),
        Err(Error::TrimmingDegreeTooLarge)
    ));
    println!(
        "SRS 最大次数 {}，承诺密钥支持到 {} 次",
        srs.max_degree(),
        ck.supported_degree()
    );

    // 2. 固定 Z09 的 f(t) = 1 + 2t + t²。承诺发给验证者，开启所需的状态留在证明端。
    let polynomial = Poly::from_coefficients_slice(&[1, 2, 1].map(Fr::from));
    let f = LabeledPolynomial::new("f".into(), polynomial, None, None);
    let (commitments, states) = Kzg::commit(&ck, [&f], None)?;
    let commitment = commitments[0].commitment();

    // 不知道 τ 也能用系数和公开的点计算 f(τ)G。非隐藏承诺允许别人猜测 f 并重算。
    let msm = G1Projective::msm(&ck.powers, f.coeffs()).expect("三个系数对应三个点");
    assert_eq!(msm.into_affine(), commitment.comm.0);
    println!(
        "用 {} 个 G1 点做多标量乘法，结果与承诺一致",
        ck.powers.len()
    );

    // 3. 先按基础 KZG 公式手算。把 Z09 的商 q(t) = 5 + t 编码成 W = q(τ)G。
    let z = Fr::from(3);
    let value = f.evaluate(&z);
    assert_eq!(value, Fr::from(16));
    let difference = f.polynomial() - &Poly::from_coefficients_slice(&[value]);
    let q = &difference / &Poly::from_coefficients_slice(&[-z, Fr::ONE]);
    let witness = G1Projective::msm(&ck.powers[..q.coeffs().len()], q.coeffs())
        .expect("商的次数低于 f 的次数");

    // 4. 库内部也做了多项式除法。Marlin 接口会从记录派生组合系数，即使只开一个多项式。
    // 因此下面比较验证结果，不能直接假设库返回的证明点等于手算的 W。
    let mut transcript = opening_transcript(commitment, z, value);
    let proof = Kzg::open(&ck, [&f], &commitments, &z, &mut transcript, &states, None)?;

    // 5. 验证端利用公开的 H、τH 检查 e(C − vG, H) = e(W, τH − zH)。
    // 保留原承诺和证明，只改变声称的求值。库验证也要按当前声明重建记录。
    let key = &vk.vk;
    let right = Bls12_381::pairing(witness, key.beta_h.into_group() - key.h * z);
    for (claimed, expected) in [(value, true), (value + Fr::ONE, false)] {
        let left = Bls12_381::pairing(commitment.comm.0.into_group() - key.g * claimed, key.h);
        let pairing_ok = left == right;
        let mut transcript = opening_transcript(commitment, z, claimed);
        let accepted = Kzg::check(
            &vk,
            &commitments,
            &z,
            [claimed],
            &proof,
            &mut transcript,
            None,
        )?;
        assert_eq!(pairing_ok, expected);
        assert_eq!(accepted, pairing_ok);
        println!("z = {z}，v = {claimed}，配对等式：{pairing_ok}，库验证：{accepted}");
    }
    Ok(())
}

// 沿用 C01c 的 Poseidon 参数。本课只查询固定标签 f 的一个点。
// 编码顺序为协议标签、压缩承诺、点和值。每次从相同的初始状态开始。
fn opening_transcript(commitment: &Commitment<Bls12_381>, z: Fr, value: Fr) -> PoseidonSponge<Fr> {
    let (ark, mds) = find_poseidon_ark_and_mds::<Fr>(u64::from(Fr::MODULUS_BIT_SIZE), 2, 8, 31, 0);
    let config = PoseidonConfig::new(8, 31, 17, mds, ark, 2, 1);
    let mut sponge = PoseidonSponge::new(&config);
    let mut bytes = Vec::new();
    commitment
        .serialize_compressed(&mut bytes)
        .expect("写入内存");
    sponge.absorb(&b"rust-arkworks/Z10/f/v1".as_slice());
    sponge.absorb(&bytes);
    sponge.absorb(&z);
    sponge.absorb(&value);
    sponge
}

// 练习
// 1. 保留承诺，在 z = 4 处重新开启。先算出 f(4)，再分别用新旧证明验证。
// 2. 给 f 加一个三次项。SRS 和裁剪后的承诺密钥各自能支持这个次数吗？
//
// 接口练习
// 把 trim 的隐藏查询上界改成 1，把 LabeledPolynomial::new 的末项改为 Some(1)，
// 向 commit 传入 Some(&mut OsRng)。只用库接口比较两次承诺并分别开启，切勿套用上面的非隐藏公式。
