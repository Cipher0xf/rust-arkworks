// 第 A07 课　FFT 与 IFFT
// 在仓库根目录运行 cargo run --example A07_fft
// 前置知识是第 A05a、A05b 课的多项式求值和插值。
// 第 A02 课用小素域演示了怎样构造指定阶数的单位根。
// 学习目标是认识单位根生成的求值域，用 FFT 和 IFFT 转换表示并计算多项式乘积。
//
// 预期输出（不含 Cargo 提示）
// 基 2 求值域：3 个系数 → 4 个求值点
// 求值点顺序：1，ω，−1，−ω
// FFT 与逐点求值一致：true
// f(1) = 4，f(−1) = 0
// IFFT 恢复补零后的系数：[1, 2, 1, 0]
// FFT 乘法（8 个点）：[1, 2, 3, 4, 2, 0, 0, 0]
// 循环卷积（4 个点）：[3, 2, 3, 4]

use ark_bls12_381::Fr;
use ark_ff::{AdditiveGroup, Field};
use ark_poly::univariate::DensePolynomial;
use ark_poly::{DenseUVPolynomial, EvaluationDomain, Polynomial, Radix2EvaluationDomain};

fn main() {
    // 1. 沿用第 A05a 课的 f(t) = 1 + 2t + t²，按次数从低到高列出系数。
    // 基 2 求值域的大小必须是 2 的幂，3 个系数对应的最小大小是 4。
    let coefficients = [1_u64, 2, 1].map(Fr::from);
    let polynomial = DensePolynomial::from_coefficients_slice(&coefficients);
    let domain = Radix2EvaluationDomain::<Fr>::new(coefficients.len())
        .expect("Fr 支持大小为 4 的基 2 求值域");
    assert_eq!(domain.size(), 4);
    println!(
        "基 2 求值域：{} 个系数 → {} 个求值点",
        coefficients.len(),
        domain.size()
    );

    // 2. ω 是阶为 4 的单位根。它的前四个幂依次给出域中的四个点。
    let omega = domain.group_gen();
    assert_eq!(omega.pow([4]), Fr::ONE);
    assert_eq!(omega.square(), -Fr::ONE);
    let points: Vec<_> = domain.elements().collect();
    assert_eq!(points, [Fr::ONE, omega, -Fr::ONE, -omega]);
    println!("求值点顺序：1，ω，−1，−ω");

    // 3. 用 EvaluationDomain::fft 批量求值。输出与 points 同序，逐点调用 evaluate 作为核对。
    // 需要把结果连同求值域一起保存时，可调用 polynomial.evaluate_over_domain_by_ref(domain)。
    let fft_evaluations = domain.fft(&coefficients);
    let direct_evaluations: Vec<_> = points
        .iter()
        .map(|point| polynomial.evaluate(point))
        .collect();
    let same_evaluations = fft_evaluations == direct_evaluations;
    assert!(same_evaluations);
    assert_eq!(fft_evaluations[0], Fr::from(4_u64));
    assert_eq!(fft_evaluations[2], Fr::ZERO);
    println!("FFT 与逐点求值一致：{same_evaluations}");
    println!(
        "f(1) = {}，f(−1) = {}",
        fft_evaluations[0], fft_evaluations[2]
    );

    // 4. IFFT 从同一个域上的求值还原系数。返回向量的长度是域的大小，
    // 原多项式没有 t³ 项，所以还原结果最后一项为 0。
    // 已有 Evaluations 对象时，也可调用 interpolate() 直接恢复 DensePolynomial。
    let restored_coefficients = domain.ifft(&fft_evaluations);
    let mut padded_coefficients = coefficients.to_vec();
    padded_coefficients.resize(domain.size(), Fr::ZERO);
    assert_eq!(restored_coefficients, padded_coefficients);
    println!(
        "IFFT 恢复补零后的系数：{}",
        format_coefficients(&restored_coefficients)
    );

    // 5. 现在乘以 g(t) = 1 + 2t²。在同一个域上，(f·g)(t) 等于 f(t)·g(t)。
    // 两个系数向量的长度为 m、n，乘积最多有 m + n − 1 项。
    // 本例需要容纳 5 项，所以选 8 个点。fft() 会把两组系数都补零到域的大小。
    // 对本课的稠密多项式，直接用 &f * &g 也能得到完整乘积，库会选择足够大的求值域。
    let other_coefficients = [1_u64, 0, 2].map(Fr::from);
    let product_len = coefficients.len() + other_coefficients.len() - 1;
    let product_domain =
        Radix2EvaluationDomain::<Fr>::new(product_len).expect("Fr 支持大小为 8 的基 2 求值域");
    let product = multiply_on_domain(&product_domain, &coefficients, &other_coefficients);

    // 朴素乘法逐项相乘，然后按次数累加，用它核对还原后的系数。
    let other = DensePolynomial::from_coefficients_slice(&other_coefficients);
    let direct_product = polynomial.naive_mul(&other);
    assert_eq!(direct_product.coeffs(), &[1_u64, 2, 3, 4, 2].map(Fr::from));
    let mut expected_product = direct_product.coeffs().to_vec();
    expected_product.resize(product_domain.size(), Fr::ZERO);
    assert_eq!(product, expected_product);
    println!(
        "FFT 乘法（{} 个点）：{}",
        product_domain.size(),
        format_coefficients(&product)
    );

    // 6. 用原来的四点域重算。四个求值点都满足 t⁴ = 1，所以 2t⁴ 回到常数项。
    // 这是循环卷积，结果对应乘积除以 t⁴ − 1 的余式。次数 i 回绕到 i % 4。
    // 在这个由单位根生成的域上，也可取 direct_product.divide_by_vanishing_poly(domain) 的余式。
    let cyclic_product = multiply_on_domain(&domain, &coefficients, &other_coefficients);
    let mut reduced_product = vec![Fr::ZERO; domain.size()];
    for (degree, coefficient) in direct_product.coeffs().iter().enumerate() {
        reduced_product[degree % domain.size()] += coefficient;
    }
    assert_eq!(cyclic_product, reduced_product);
    println!(
        "循环卷积（{} 个点）：{}",
        domain.size(),
        format_coefficients(&cyclic_product)
    );

    // 易错点。交换两个不同求值，就相当于修改了它们各自对应的点。
    // 取消这组注释，观察 IFFT 还原的系数为何与原系数不再相同，再恢复注释。
    // let mut wrong_order = fft_evaluations.clone();
    // wrong_order.swap(0, 2);
    // assert_eq!(domain.ifft(&wrong_order), padded_coefficients);
}

fn multiply_on_domain(domain: &Radix2EvaluationDomain<Fr>, left: &[Fr], right: &[Fr]) -> Vec<Fr> {
    let left_evaluations = domain.fft(left);
    let right_evaluations = domain.fft(right);
    // 两组求值来自同一个域，按下标相乘就是在同一点上相乘。
    // 这一步也可调用 domain.mul_polynomials_in_evaluation_domain(&left_evaluations, &right_evaluations)。
    let product_evaluations: Vec<_> = left_evaluations
        .into_iter()
        .zip(right_evaluations)
        .map(|(left_value, right_value)| left_value * right_value)
        .collect();
    domain.ifft(&product_evaluations)
}

fn format_coefficients(coefficients: &[Fr]) -> String {
    let values = coefficients
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    format!("[{values}]")
}

// 练习（先手算，再修改断言，最后运行核对）
// 1. 用同一个大小为 4 的求值域对 1 + t 做 FFT，预测 f(1) 和 f(−1) 并检查补零位置。
// 2. 单独创建一个容纳 5 个系数的基 2 求值域，检查它的大小及 IFFT 返回的系数个数。
// 3. 在 FFT 的结果上加上另一个多项式的对应求值，再做 IFFT，和系数逐项相加的结果对照。
// 4. 用原来的四点域计算 f(t)·(1 + t)，预测会不会回绕，再用朴素乘法核对。
//
// 第 A08 课会用多项式求值生成 RS 码字，再从部分已知求值插值恢复消息。
