// 第 A05b 课　插值与消失多项式
// 运行：cargo run --example A05b_interpolation_and_vanishing
// 前置：第 A05a 课的系数表示和多项式求值。
// 目标：插值恢复系数，再用消失多项式判断两个多项式在取样点上是否相等。
// 先想：两个多项式在三个点上相等，它们的系数一定相同吗？
//
// 预期输出（不含 Cargo 提示）
// 插值得到 R(t) = 2 + 3t + 4t²
// Z_H 在 3 个取样点上都为零
// W − R 除以 Z_H，商在 t = 3 处的值为 6，余式为零
// 修改后余式在 H 上的值 [1, 0, 0]

use ark_bls12_381::Fr;
use ark_ff::{AdditiveGroup, Field, Zero};
use ark_poly::{
    DenseUVPolynomial, EvaluationDomain, Evaluations, Polynomial, Radix2EvaluationDomain,
    univariate::{DenseOrSparsePolynomial, DensePolynomial},
};

fn main() {
    // 1. 只给出三个互异的取样点及其对应值，就能唯一确定一个次数小于 3 的插值多项式。
    let samples = [(0_u64, 2_u64), (1, 9), (2, 24)].map(|(x, y)| (Fr::from(x), Fr::from(y)));
    let interpolation = lagrange_interpolate(&samples).expect("插值点的横坐标互异");
    let coefficients = [2_u64, 3, 4].map(Fr::from);
    assert_eq!(interpolation.coeffs(), &coefficients);
    for (point, value) in samples {
        assert_eq!(interpolation.evaluate(&point), value);
    }
    let [constant, linear, quadratic] = coefficients;
    println!("插值得到 R(t) = {constant} + {linear}t + {quadratic}t²");

    // 重复横坐标会让某个基多项式的分母为零，无法按这个公式取逆元。
    assert!(lagrange_interpolate(&[samples[0], samples[0]]).is_none());

    // 2. 取样点集合 H = {0, 1, 2} 的消失多项式 Z_H(t) = ∏_{x∈H} (t − x)。
    // 对任意互异的取样点都可逐项相乘。若 H 由库的 EvaluationDomain 表示，
    // 可直接用 domain.vanishing_polynomial() 得到稀疏形式的消失多项式。
    let vanishing = vanishing_from_points(samples.map(|(point, _)| point));
    assert_eq!(vanishing.degree(), samples.len());
    for (point, _) in samples {
        assert!(vanishing.evaluate(&point).is_zero());
    }
    println!("Z_H 在 {} 个取样点上都为零", samples.len());

    // 3. W 和 R 在 H 上逐点相等，当且仅当 Z_H 整除 W − R。
    // 令 W(t) = R(t) + Z_H(t) · (3 + t)，再带余除以 Z_H，核对商 3 + t 和余式 0。
    let expected_quotient = DensePolynomial::from_coefficients_slice(&[3_u64, 1].map(Fr::from));
    let offset = vanishing.naive_mul(&expected_quotient);
    let candidate = &interpolation + &offset;
    for (point, value) in samples {
        assert_eq!(candidate.evaluate(&point), value);
    }

    let difference = &candidate - &interpolation;
    let divisor = DenseOrSparsePolynomial::from(&vanishing);
    let (quotient, remainder) = DenseOrSparsePolynomial::from(&difference)
        .divide_with_q_and_r(&divisor)
        .expect("Z_H 是非零多项式");
    assert_eq!(quotient, expected_quotient);
    assert!(remainder.is_zero());
    println!(
        "W − R 除以 Z_H，商在 t = 3 处的值为 {}，余式为零",
        quotient.evaluate(&Fr::from(3_u64))
    );

    // 4. 保持 W 和取样点不变，将 t = 0 处声明的值减 1，再从改后的求值表插值。
    let mut altered_samples = samples;
    altered_samples[0].1 -= Fr::ONE;
    let altered = lagrange_interpolate(&altered_samples).expect("插值点的横坐标互异");
    let altered_difference = &candidate - &altered;
    let (_, remainder) = DenseOrSparsePolynomial::from(&altered_difference)
        .divide_with_q_and_r(&divisor)
        .expect("Z_H 是非零多项式");

    // W − R' = Z_H · Q' + 余式。在 H 上第一项为零，余式的求值就是 W 与 R' 的求值之差。
    assert!(!remainder.is_zero());
    assert!(remainder.degree() < vanishing.degree());
    let [at_zero, at_one, at_two] = samples.map(|(point, _)| remainder.evaluate(&point));
    assert_eq!([at_zero, at_one, at_two], [Fr::ONE, Fr::ZERO, Fr::ZERO]);
    println!("修改后余式在 H 上的值 [{at_zero}, {at_one}, {at_two}]");

    // 5. 库对照。将 R 改在基 2 求值域上取样。三个系数需要容量至少为 3，实际域大小为 4。
    let domain = Radix2EvaluationDomain::<Fr>::new(coefficients.len()).expect("Fr 支持四点域");
    let domain_samples: Vec<_> = domain
        .elements()
        .map(|point| (point, interpolation.evaluate(&point)))
        .collect();

    // 求值表按 domain.elements() 的顺序排列。这里先从任意点的求值恢复 R，再在新域上重新取样。
    let domain_values = domain_samples.iter().map(|&(_, value)| value).collect();
    let library_interpolation =
        Evaluations::from_vec_and_domain(domain_values, domain).interpolate();
    let manual_interpolation = lagrange_interpolate(&domain_samples).expect("域内各点互异");
    assert_eq!(library_interpolation, manual_interpolation);
    assert_eq!(library_interpolation, interpolation);

    // domain.vanishing_polynomial() 返回稀疏形式。转成稠密形式后，再逐项对照系数。
    let library_vanishing = DensePolynomial::from(domain.vanishing_polynomial());
    assert_eq!(library_vanishing, vanishing_from_points(domain.elements()));
}

fn linear_factor(root: Fr) -> DensePolynomial<Fr> {
    // 沿用第 A05a 课的顺序，先写常数项，再写一次项。
    DensePolynomial::from_coefficients_slice(&[-root, Fr::ONE])
}

// 直接将取样点对应的一次因子连乘。调用方保证各点互异。
fn vanishing_from_points(points: impl IntoIterator<Item = Fr>) -> DensePolynomial<Fr> {
    let mut product = DensePolynomial::from_coefficients_slice(&[Fr::ONE]);
    for point in points {
        product = product.naive_mul(&linear_factor(point));
    }
    product
}

fn lagrange_interpolate(samples: &[(Fr, Fr)]) -> Option<DensePolynomial<Fr>> {
    // 手写拉格朗日公式可以处理任意互异取样点。对于第 A07a 课那样的结构化求值域，
    // 可用 Evaluations::from_vec_and_domain(values, domain).interpolate() 恢复多项式。
    // 传入的 values 要与 domain.elements() 的点按顺序对应。
    let mut result = DensePolynomial::zero();
    for (index, &(point, value)) in samples.iter().enumerate() {
        let mut numerator = DensePolynomial::from_coefficients_slice(&[Fr::ONE]);
        let mut denominator = Fr::ONE;

        // 构造 L_i(t) = ∏_{j≠i} (t - x_j) / (x_i - x_j)。
        // L_i 在 x_i 处取 1，在其余取样点取 0。
        for (other_index, &(other_point, _)) in samples.iter().enumerate() {
            if index == other_index {
                continue;
            }
            numerator = numerator.naive_mul(&linear_factor(other_point));
            denominator *= point - other_point;
        }

        // 将每个基多项式乘以对应的 y_i，再相加。
        let weight = value * denominator.inverse()?;
        let term = &numerator * weight;
        result += &term;
    }
    Some(result)
}

// 练习（先手算，再修改断言，最后运行核对）
// 1. 把取样对的顺序倒过来，检查插值系数和消失多项式是否改变。
// 2. 将 W − R 中的因子 3 + t 改成常数 5，预测整除检查和商的求值。
// 3. 改动 t = 1 处的声明，预测余式在 H 上哪一个位置将变成非零。
//
// 接口练习
// 用 domain.elements() 重建求值表，交换其中两个不同的值后再调用 interpolate()。
// 用 evaluate() 核对哪两个点的值变了，再检查还原顺序后能否恢复 R。
//
// 第 A06a 课用带余除法求多项式 GCD，第 A06b 课用不可约多项式构造扩域。
// 第 A07a 课在由单位根生成的求值域上用 NTT 批量求值，再用 INTT 恢复系数。
