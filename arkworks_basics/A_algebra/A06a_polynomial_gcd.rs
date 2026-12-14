// 第 A06a 课　多项式欧几里得算法
// 运行：cargo run --example A06a_polynomial_gcd
// 前置：第 A01 课的欧几里得算法和第 A05b 课的多项式带余除法。
// 目标：用余式迭代求 GCD，消除非零常数倍带来的歧义，并处理零多项式。
// 先想：一个输入乘上非零常数后，首一 GCD 会变吗？
//
// 预期输出（不含 Cargo 提示）
// Fr[t] 的首一 GCD = 1 + 1t
// 零多项式边界检查通过

use ark_bls12_381::Fr;
use ark_ff::{Field, Zero};
use ark_poly::{
    DenseUVPolynomial, Polynomial,
    univariate::{DenseOrSparsePolynomial, DensePolynomial},
};

fn main() {
    // 1. 在 Fr[t] 中构造 2(t + 1)(t + 2) 与 (t + 1)(t + 3)。
    // 二者的共同一次因子是 t + 1。GCD 在相差非零常数倍的意义下唯一，取首一代表元即可消除歧义。
    let shared = DensePolynomial::from_coefficients_slice(&[1_u64, 1].map(Fr::from));
    let left_factor = DensePolynomial::from_coefficients_slice(&[2_u64, 1].map(Fr::from));
    let right_factor = DensePolynomial::from_coefficients_slice(&[3_u64, 1].map(Fr::from));
    let monic_left = shared.naive_mul(&left_factor);
    let left = &monic_left * Fr::from(2_u64);
    let right = shared.naive_mul(&right_factor);
    let gcd = monic_gcd(left.clone(), right);
    assert_eq!(gcd, shared);
    println!(
        "Fr[t] 的首一 GCD = {} + {}t",
        gcd.coeffs()[0],
        gcd.coeffs()[1]
    );

    // 2. 一项为零时将另一项首一化。两项都为零时，本例约定结果为零。
    let zero = DensePolynomial::zero();
    assert_eq!(monic_gcd(left.clone(), zero.clone()), monic_left);
    assert_eq!(monic_gcd(zero.clone(), left), monic_left);
    assert!(monic_gcd::<Fr>(zero.clone(), zero).is_zero());
    println!("零多项式边界检查通过");
}

fn monic_gcd<F: Field>(
    mut left: DensePolynomial<F>,
    mut right: DensePolynomial<F>,
) -> DensePolynomial<F> {
    // ark-poly 0.5 提供 DenseOrSparsePolynomial::divide_with_q_and_r。
    // GCD 由本函数组织余式迭代，再把最后一个非零多项式变成首一多项式。
    // 每步用右边的多项式和余式替换原来的两项。非零余式的次数低于除数，共同因子保持不变。
    while !right.is_zero() {
        let (_, remainder) = DenseOrSparsePolynomial::from(&left)
            .divide_with_q_and_r(&DenseOrSparsePolynomial::from(&right))
            .expect("除数为非零多项式");
        left = right;
        right = remainder;
    }
    if left.is_zero() {
        // 本课约定 gcd(0, 0) = 0。
        return left;
    }
    let leading = left.coeffs()[left.degree()];
    left * leading.inverse().expect("非零多项式的首项系数非零")
}

// 练习（先手算，再修改断言，最后运行核对）
// 1. 用 t + 2 和 t + 3 做 GCD，预测首一结果，再改用非零常数乘其中一项重试。
// 2. 令两个输入都是 t + 1 的非零常数倍，检查得到的首一 GCD。
//
// 接口练习
// 给 monic_gcd 的两个参数都传入副本。用 divide_with_q_and_r 分别将原输入
// 除以算出的非零 GCD，检查两个余式是否都为零。
