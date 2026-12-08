// 第 A06 课　多项式 GCD 与二次扩域
// 在仓库根目录运行 cargo run --example A06_polynomial_gcd_and_extensions
// 前置知识是第 A01 课的欧几里得算法和第 A05b 课的多项式带余除法。
// 学习目标是用余式迭代求首一 GCD，再用多项式取余理解二次扩域的乘法。
//
// 预期输出（不含 Cargo 提示）
// Fr[t] 的首一 GCD = 1 + 1t
// 零多项式边界检查通过
// u² + 1 在 F7 中的根数 = 0
// F7 扩域乘积 = 2 + 3u
// F7 扩域中 1 + 2u 的逆元 = 3 + 1u
// BLS12-381 Fq2 乘积 = −5 + 10u

use ark_bls12_381::{Fq, Fq2, Fr};
use ark_ff::{AdditiveGroup, Field, Fp64, MontBackend, MontConfig, Zero};
use ark_poly::{
    DenseUVPolynomial, Polynomial,
    univariate::{DenseOrSparsePolynomial, DensePolynomial},
};

// 7 是素数，3 生成模 7 的非零元素乘法群。ark-ff 负责系数的模 7 运算。
#[derive(MontConfig)]
#[modulus = "7"]
#[generator = "3"]
struct F7Config;
type F7 = Fp64<MontBackend<F7Config, 1>>;

fn main() {
    // 1. 在 Fr[t] 中构造 2(t + 1)(t + 2) 与 (t + 1)(t + 3)。
    // 两者共享 t + 1。乘以非零常数 2 后，最终仍把 GCD 的最高次系数归一为 1。
    let shared = DensePolynomial::from_coefficients_slice(&[1_u64, 1].map(Fr::from));
    let left_factor = DensePolynomial::from_coefficients_slice(&[2_u64, 1].map(Fr::from));
    let right_factor = DensePolynomial::from_coefficients_slice(&[3_u64, 1].map(Fr::from));
    let normalized_left = shared.naive_mul(&left_factor);
    let left = &normalized_left * Fr::from(2_u64);
    let right = shared.naive_mul(&right_factor);
    let gcd = monic_gcd(left.clone(), right);
    assert_eq!(gcd, shared);
    println!(
        "Fr[t] 的首一 GCD = {} + {}t",
        gcd.coeffs()[0],
        gcd.coeffs()[1]
    );

    let zero = DensePolynomial::zero();
    assert_eq!(monic_gcd(left.clone(), zero.clone()), normalized_left);
    assert_eq!(monic_gcd(zero.clone(), left), normalized_left);
    assert!(monic_gcd::<Fr>(zero.clone(), zero).is_zero());
    println!("零多项式边界检查通过");

    // 2. 二次式 u² + 1 在 F7 没有根，因此不可约。扩域 F7[u]/(u² + 1) 有 7² 个元素。
    // 每个元素有唯一的低次代表元 a + bu。取余关系 u² = −1 可直接代入乘法。
    let modulus = DensePolynomial::from_coefficients_slice(&[F7::ONE, F7::ZERO, F7::ONE]);
    let root_count = (0_u64..7)
        .map(F7::from)
        .filter(|element| modulus.evaluate(element).is_zero())
        .count();
    assert_eq!(root_count, 0);
    println!("u² + 1 在 F7 中的根数 = {root_count}");

    let toy_left = [1_u64, 2].map(F7::from);
    let toy_right = [3_u64, 4].map(F7::from);
    let [constant, linear] = multiply_quadratic(toy_left, toy_right);
    assert_eq!([constant, linear], [2_u64, 3].map(F7::from));
    println!("F7 扩域乘积 = {constant} + {linear}u");

    // 3. 1 + 2u 的代表多项式与模多项式互素。也可直接用共轭计算逆元。
    // (a + bu)(a − bu) = a² + b²。把共轭的两个系数各乘这个域元素的逆。
    let representative = DensePolynomial::from_coefficients_slice(&toy_left);
    assert_eq!(monic_gcd(modulus, representative).coeffs(), &[F7::ONE]);
    let [a, b] = toy_left;
    let inverse_norm = (a.square() + b.square()).inverse().expect("范数非零");
    let inverse = [a * inverse_norm, -b * inverse_norm];
    assert_eq!(inverse, [3_u64, 1].map(F7::from));
    assert_eq!(multiply_quadratic(toy_left, inverse), [F7::ONE, F7::ZERO]);
    println!("F7 扩域中 1 + 2u 的逆元 = {} + {}u", inverse[0], inverse[1]);

    // 4. BLS12-381 的 Fq2 也用 u² = −1。它的系数属于曲线基域 Fq，按 Fq 的模数计算。
    // 用 Fq2::new(a, b) 构造，用 * 求乘积，用 Field::inverse 求逆元。
    let left = [1_u64, 2].map(Fq::from);
    let right = [3_u64, 4].map(Fq::from);
    let product = Fq2::new(left[0], left[1]) * Fq2::new(right[0], right[1]);
    assert_eq!([product.c0, product.c1], multiply_quadratic(left, right));
    assert_eq!(
        [product.c0, product.c1],
        [-Fq::from(5_u64), Fq::from(10_u64)]
    );
    // 对常数项取负后打印小整数，直接读出算式中的负系数。
    println!("BLS12-381 Fq2 乘积 = −{} + {}u", -product.c0, product.c1);
}

fn monic_gcd<F: Field>(
    mut left: DensePolynomial<F>,
    mut right: DensePolynomial<F>,
) -> DensePolynomial<F> {
    // ark-poly 0.5 提供 DenseOrSparsePolynomial::divide_with_q_and_r。
    // GCD 由本函数组织余式迭代，再把最后一个非零多项式变成首一多项式。
    // 每步用 right 和余式替换两项。余式的次数下降，共同因子保持不变。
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

fn multiply_quadratic<F: Field>([a, b]: [F; 2], [c, d]: [F; 2]) -> [F; 2] {
    // 展开两个一次式，把 bd·u² 替换为 −bd，再按常数项和一次项整理。
    // 若要用库表示 F7 扩域，可实现 ark_ff::Fp2Config，将基域设为 F7，
    // 配置二次非剩余 −1 和 Frobenius 系数，再用 Fp2::<Config>::new(a, b)、* 和 inverse()。
    [a * c - b * d, a * d + b * c]
}

// 练习（先手算，再修改并运行核对）
// 1. 用 t + 2 和 t + 3 做 GCD，预测首一结果，再改用非零常数乘其中一项重试。
// 2. 把模多项式换成 u² − 1，找出它在 F7 中的根。用带余除法验证 (u − 1)(u + 1) 的余式为 0，指出这两个非零因子。
// 3. 计算 F7 二次扩域中 2 + u 的逆元，用乘积等于 1 核对。
