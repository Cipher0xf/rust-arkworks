// 第 A07b 课　快速多项式乘法与循环卷积
// 运行：cargo run --example A07b_convolution
// 前置：第 A07a 课的正、逆变换和第 A05b 课的消失多项式。
// 目标：通过逐点相乘计算多项式乘积，并用消失多项式解释变换长度不足时的回绕。
// 先想：用四个点计算四次乘积，t⁴ 的系数会落在哪一项？
//
// 预期输出（不含 Cargo 提示）
// NTT 乘法（8 个点）：[1, 2, 3, 4, 2, 0, 0, 0]
// 循环卷积（4 个点）：[3, 2, 3, 4]

#[path = "../shared/display.rs"]
mod display;
#[path = "../shared/f17.rs"]
mod f17;

use ark_poly::{
    DenseUVPolynomial, EvaluationDomain, Radix2EvaluationDomain, univariate::DensePolynomial,
};
use display::format_elements;
use f17::F17;

fn main() {
    // 1. 沿用第 A07a 课的 f(t) = 1 + 2t + t²。
    let coefficients = [1_u64, 2, 1].map(F17::from);
    // 乘以 g(t) = 1 + 2t²。乘积次数为 4，至少需要 5 个点，因此将变换长度取为 8。
    // 手算得 f·g = 1 + 2t + 3t² + 4t³ + 2t⁴。普通乘积也可直接调用 DensePolynomial 的 * 运算。
    let other_coefficients = [1_u64, 0, 2].map(F17::from);
    let product_len = coefficients.len() + other_coefficients.len() - 1;
    let product_size = product_len.next_power_of_two();
    let product_domain = Radix2EvaluationDomain::<F17>::new(product_len).expect("F17 支持八点域");
    assert_eq!(product_domain.size(), product_size);
    let product = multiply_via_ntt(&coefficients, &other_coefficients, product_domain);
    assert_eq!(product, [1_u64, 2, 3, 4, 2, 0, 0, 0].map(F17::from));
    println!(
        "NTT 乘法（{product_size} 个点）：{}",
        format_elements(&product)
    );

    // 2. 用系数逐项相乘的朴素算法独立核对，再对照库的逐点乘法接口。
    let f = DensePolynomial::from_coefficients_slice(&coefficients);
    let g = DensePolynomial::from_coefficients_slice(&other_coefficients);
    let full_product = DensePolynomial::from_coefficients_slice(&product);
    assert_eq!(full_product, f.naive_mul(&g));
    let product_values = product_domain.mul_polynomials_in_evaluation_domain(
        &product_domain.fft(&coefficients),
        &product_domain.fft(&other_coefficients),
    );
    let library_coefficients = product_domain.ifft(&product_values);
    assert_eq!(library_coefficients, product);

    // 3. 用原来的四点域重算。四个求值点都满足 t⁴ = 1，所以 2t⁴ 回到常数项。
    // 这是循环卷积，结果对应乘积除以 t⁴ − 1 的余式。次数 i 回绕到 i % 4。
    let domain = Radix2EvaluationDomain::<F17>::new(4).expect("F17 支持四点域");
    let size = domain.size();
    let cyclic_product = multiply_via_ntt(&coefficients, &other_coefficients, domain);
    assert_eq!(cyclic_product, [3_u64, 2, 3, 4].map(F17::from));
    // 库对照。将完整乘积除以四点域的消失多项式 t⁴ − 1，余式与循环卷积一致。
    let (_, remainder) = full_product.divide_by_vanishing_poly(domain);
    assert_eq!(
        remainder,
        DensePolynomial::from_coefficients_slice(&cyclic_product)
    );
    println!(
        "循环卷积（{size} 个点）：{}",
        format_elements(&cyclic_product)
    );
}

// fft 自动补零。两个输入必须用相同的求值点和顺序，才能逐点相乘。
fn multiply_via_ntt(left: &[F17], right: &[F17], domain: Radix2EvaluationDomain<F17>) -> Vec<F17> {
    assert!(left.len() <= domain.size() && right.len() <= domain.size());
    let left_values = domain.fft(left);
    let right_values = domain.fft(right);
    let product_values: Vec<_> = left_values
        .into_iter()
        .zip(right_values)
        .map(|(left_value, right_value)| left_value * right_value)
        .collect();
    domain.ifft(&product_values)
}

// 练习（先手算，再修改断言，最后运行核对）
// 1. 用四点域计算 f(t)·(1 + t)，用系数展开核对结果并判断是否回绕。
// 2. 改用 g(t) = t²，预测四点变换中哪一项会回到常数项。
//
// 接口练习
// 对八点域调用 divide_by_vanishing_poly，核对商为零、余式为完整乘积。
//
// 第 A08a 课会用多项式求值生成 RS 码字，再从部分已知求值插值恢复消息。
