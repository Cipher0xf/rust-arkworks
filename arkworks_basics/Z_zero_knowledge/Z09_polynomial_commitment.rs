// 第 Z09 课　多项式承诺入门
// 运行：cargo run --example Z09_polynomial_commitment
// 前置：第 A05b 课的消失多项式、第 Z02 课的承诺与打开。
// 目标：用带余除法检查求值声明，找出 KZG 开启证明中要用的商多项式。
// 先想：固定 f 和 z，只把声称的值从 16 换成 17，商和余式各会怎样变化？
//
// 预期输出（不含 Cargo 提示）
// f(t) = t² + 2t + 1，f(3) = 16
// v = 16，商为 t + 5，余式为 0
// v = 17，商为 t + 5，余式为 −1
// 公开商和正确的求值后，可以恢复 f 的全部系数

use ark_bls12_381::Fr;
use ark_ff::{Field, Zero};
use ark_poly::{
    DenseUVPolynomial, Polynomial,
    univariate::{DenseOrSparsePolynomial, DensePolynomial},
};

type Poly = DensePolynomial<Fr>;

fn main() {
    // 1. 假定承诺者已经固定 f，随后收到查询点 z。本课先让双方都看到系数。
    let f = Poly::from_coefficients_slice(&[1, 2, 1].map(Fr::from));
    let z = Fr::from(3);
    let value = f.evaluate(&z);
    assert_eq!(value, Fr::from(16));
    println!("f(t) = t² + 2t + 1，f({z}) = {value}");

    // 2. 单点集合 {z} 的消失多项式是 t − z。
    // f(t) − v = (t − z)q(t) + r。代入 t = z，常数余式 r 正好等于 f(z) − v。
    let divisor = Poly::from_coefficients_slice(&[-z, Fr::ONE]);
    let (q, remainder) = divide_claim(&f, &divisor, value);
    assert_eq!(q.coeffs(), &[Fr::from(5), Fr::ONE]);
    assert!(remainder.is_zero());
    println!("v = {value}，商为 t + {}，余式为 0", q[0]);

    // 3. 减去的常数增大 1，余式就减少 1。用域中的 −1 断言，避免打印很长的剩余类代表元。
    let wrong = value + Fr::ONE;
    let (same_q, remainder) = divide_claim(&f, &divisor, wrong);
    assert_eq!(same_q, q);
    assert_eq!(remainder.coeffs(), &[-Fr::ONE]);
    assert_eq!(remainder.evaluate(&z), value - wrong);
    println!("v = {wrong}，商为 t + {}，余式为 −1", same_q[0]);

    // 4. 若直接发送 q 的系数，接收方用公开的 z、v 就能恢复 f。
    // Z10 会对 f 作承诺，用群元素证明一次求值，验证者无需接收 f 和 q 的系数表。
    let recovered = &divisor.naive_mul(&q) + &Poly::from_coefficients_slice(&[value]);
    assert_eq!(recovered, f);
    println!("公开商和正确的求值后，可以恢复 f 的全部系数");
}

fn divide_claim(f: &Poly, divisor: &Poly, claimed: Fr) -> (Poly, Poly) {
    let difference = f - &Poly::from_coefficients_slice(&[claimed]);
    DenseOrSparsePolynomial::from(&difference)
        .divide_with_q_and_r(&DenseOrSparsePolynomial::from(divisor))
        .expect("一次多项式 t − z 恒非零")
}

// 练习
// 1. 改用 z = 0，手算 q 和 f(0)。哪些项会直接出现在原多项式的系数表中？
// 2. 若接收方只知道 f 的次数至多为 2，得到几个互异点的求值后就能插值恢复 f？
//
// 接口练习
// 用 Polynomial::evaluate 在 t = 2 和 t = 4 处核对两次带余除法的等式。
// 第二次先省略余式，再把余式加回来，比较两边的差。
