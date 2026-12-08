// 第 06 课　FFT 与 IFFT
// 在仓库根目录运行 cargo run --example 06_fft
// 前置知识是第 04、05 课的多项式求值和插值。
// 学习目标是认识单位根生成的求值域，用 FFT 和 IFFT 在系数与求值之间转换。
//
// 预期输出（不含 Cargo 提示）
// 基 2 求值域：3 个系数 → 4 个求值点
// 求值点顺序：1，ω，−1，−ω
// FFT 与逐点求值一致：true
// f(1) = 4，f(−1) = 0
// IFFT 恢复补零后的系数：[1, 2, 1, 0]

use ark_bls12_381::Fr;
use ark_ff::{AdditiveGroup, Field};
use ark_poly::univariate::DensePolynomial;
use ark_poly::{DenseUVPolynomial, EvaluationDomain, Polynomial, Radix2EvaluationDomain};

fn main() {
    // 1. 沿用第 04 课的 f(t) = 1 + 2t + t²，按次数从低到高列出系数。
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

    // 3. FFT 批量求值。结果的下标与 points 一一对应，先用逐点求值核对。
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
    let restored_coefficients = domain.ifft(&fft_evaluations);
    let mut padded_coefficients = coefficients.to_vec();
    padded_coefficients.resize(domain.size(), Fr::ZERO);
    assert_eq!(restored_coefficients, padded_coefficients);
    let displayed_coefficients = restored_coefficients
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    println!("IFFT 恢复补零后的系数：[{displayed_coefficients}]");

    // 易错点。交换两个不同求值，就相当于修改了它们各自对应的点。
    // 取消这组注释，观察 IFFT 还原的系数为何与原系数不再相同，再恢复注释。
    // let mut wrong_order = fft_evaluations.clone();
    // wrong_order.swap(0, 2);
    // assert_eq!(domain.ifft(&wrong_order), padded_coefficients);
}

// 练习（先手算，再修改断言，最后运行核对）
// 1. 用同一个大小为 4 的求值域对 1 + t 做 FFT，预测 f(1) 和 f(−1) 并检查补零位置。
// 2. 单独创建一个容纳 5 个系数的基 2 求值域，检查它的大小及 IFFT 返回的系数个数。
// 3. 在 FFT 的结果上加上另一个多项式的对应求值，再做 IFFT，和系数逐项相加的结果对照。
//
// 下一课会用多项式求值生成 RS 码字，再从部分已知求值插值恢复消息。
