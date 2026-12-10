// 第 A07 课　数论变换（NTT）与卷积
// 在仓库根目录运行 cargo run --example A07_ntt_and_convolution
// 前置知识是第 A02b 课的单位根，以及第 A05a、A05b 课的多项式求值和插值。
// 学习目标是手写基 2 蝶形，在系数和求值表示间转换，再用变换计算多项式乘积和循环卷积。
//
// 取本原 N 次单位根 ω，即乘法阶恰为 N 的元素。离散傅里叶变换（DFT）的第 k 项是多项式在 ω^k 处的值。
// FFT 和 IFFT 分别快速计算正、逆 DFT。在含有所需单位根的有限域中，正、逆变换称为 NTT 和 INTT。
// 本例用同一套基 2 蝶形计算两种变换。逆变换改用 ω⁻¹，并将每项乘以 N⁻¹。
//
// 预期输出（不含 Cargo 提示）
// F17 的四阶单位根：13
// 求值点顺序：[1, 13, 16, 4]
// NTT 求值：[4, 9, 0, 8]
// INTT 恢复补零后的系数：[1, 2, 1, 0]
// NTT 乘法（8 个点）：[1, 2, 3, 4, 2, 0, 0, 0]
// 循环卷积（4 个点）：[3, 2, 3, 4]

use ark_ff::{AdditiveGroup, FftField, Field, Fp64, MontBackend, MontConfig};
use ark_poly::{
    DenseUVPolynomial, EvaluationDomain, Radix2EvaluationDomain, univariate::DensePolynomial,
};

// 沿用第 A02b 课的模 17 素域和原根 3，方便手算核对求值结果。
#[derive(MontConfig)]
#[modulus = "17"]
#[generator = "3"]
struct F17Config;
type F17 = Fp64<MontBackend<F17Config, 1>>;

fn main() {
    // 1. 沿用第 A05a 课的 f(t) = 1 + 2t + t²，按次数从低到高列出系数。
    // 变换长度既要是 2 的幂，也要整除 F17 的非零元素乘法群的阶 16。
    let coefficients = [1_u64, 2, 1].map(F17::from);
    let size = coefficients.len().next_power_of_two();
    let mut padded = coefficients.to_vec();
    padded.resize(size, F17::ZERO);

    let omega = F17::get_root_of_unity(size as u64).expect("F17 有四阶单位根");
    assert_eq!(omega, F17::from(13_u64));
    assert_eq!(omega.square(), -F17::ONE);
    let points = [F17::ONE, omega, omega.square(), omega.pow([3])];
    println!("F17 的四阶单位根：{omega}");
    println!("求值点顺序：{}", format_values(&points));

    // 2. 手算 f(1)、f(13)、f(16)、f(4) 在模 17 下的值，核对蝶形输出的顺序。
    let evaluations = radix2_ntt(&padded, omega);
    assert_eq!(evaluations, [4_u64, 9, 0, 8].map(F17::from));
    println!("NTT 求值：{}", format_values(&evaluations));

    let restored = inverse_radix2_ntt(&evaluations, omega);
    assert_eq!(restored, padded);
    println!("INTT 恢复补零后的系数：{}", format_values(&restored));

    // 库对照。EvaluationDomain::new 接收所需容量，fft 会将系数补零至域大小。
    let domain = Radix2EvaluationDomain::<F17>::new(coefficients.len()).expect("F17 支持四点域");
    assert_eq!(domain.group_gen(), omega);
    let library_values = domain.fft(&coefficients);
    assert_eq!(library_values, evaluations);
    assert_eq!(domain.ifft(&library_values), restored);

    // 3. 乘以 g(t) = 1 + 2t²。乘积次数为 4，至少需要 5 个点，因此将变换长度取为 8。
    // 手算得 f·g = 1 + 2t + 3t² + 4t³ + 2t⁴。普通乘积也可直接调用 DensePolynomial 的 * 运算。
    let other_coefficients = [1_u64, 0, 2].map(F17::from);
    let product_len = coefficients.len() + other_coefficients.len() - 1;
    let product_size = product_len.next_power_of_two();
    let product = multiply_via_ntt(&coefficients, &other_coefficients, product_size);
    assert_eq!(product, [1_u64, 2, 3, 4, 2, 0, 0, 0].map(F17::from));
    println!(
        "NTT 乘法（{product_size} 个点）：{}",
        format_values(&product)
    );

    // 库对照。在容量足够的同一个求值域中逐项相乘，再做逆变换得到完整乘积。
    let product_domain = Radix2EvaluationDomain::<F17>::new(product_len).expect("F17 支持八点域");
    let product_values = product_domain.mul_polynomials_in_evaluation_domain(
        &product_domain.fft(&coefficients),
        &product_domain.fft(&other_coefficients),
    );
    let library_coefficients = product_domain.ifft(&product_values);
    assert_eq!(library_coefficients, product);

    // 4. 用原来的四点域重算。四个求值点都满足 t⁴ = 1，所以 2t⁴ 回到常数项。
    // 这是循环卷积，结果对应乘积除以 t⁴ − 1 的余式。次数 i 回绕到 i % 4。
    let cyclic_product = multiply_via_ntt(&coefficients, &other_coefficients, size);
    assert_eq!(cyclic_product, [3_u64, 2, 3, 4].map(F17::from));
    // 库对照。将完整乘积除以四点域的消失多项式 t⁴ − 1，余式与循环卷积一致。
    let library_product = DensePolynomial::from_coefficients_vec(library_coefficients);
    let (_, remainder) = library_product.divide_by_vanishing_poly(domain);
    assert_eq!(
        remainder,
        DensePolynomial::from_coefficients_slice(&cyclic_product)
    );
    println!(
        "循环卷积（{size} 个点）：{}",
        format_values(&cyclic_product)
    );

    // 易错点。交换两个不同求值，就相当于修改了它们各自对应的点。
    // 取消这组注释，观察 INTT 还原的系数为何与原系数不再相同，再恢复注释。
    // let mut wrong_order = evaluations.clone();
    // wrong_order.swap(0, 2);
    // assert_eq!(inverse_radix2_ntt(&wrong_order, omega), padded);
}

// 输入长度为 N，omega 的阶恰为 N。输出按 1, omega, …, omega^(N−1) 的求值点顺序排列。
fn radix2_ntt<F: Field>(coefficients: &[F], omega: F) -> Vec<F> {
    let size = coefficients.len();
    assert!(size.is_power_of_two(), "基 2 变换要求长度是 2 的幂");
    if size == 1 {
        return coefficients.to_vec();
    }

    // f(t) = even(t²) + t·odd(t²)。omega² 的阶为 N/2，两半都在它的各次幂上求值。
    let (even, odd): (Vec<_>, Vec<_>) = coefficients
        .chunks_exact(2)
        .map(|pair| (pair[0], pair[1]))
        .unzip();
    let half_root = omega.square();
    let even_evaluations = radix2_ntt(&even, half_root);
    let odd_evaluations = radix2_ntt(&odd, half_root);

    // omega^(N/2) = −1。对 t = omega^k 和 −t，t² 相同，奇数次部分的权重符号相反。
    // 蝶形用一对和、差得到这两个点的值，每一层合并只需 O(N) 次域运算。
    let mut evaluations = vec![F::ZERO; size];
    let mut weight = F::ONE;
    for (index, (even_value, odd_value)) in even_evaluations
        .into_iter()
        .zip(odd_evaluations)
        .enumerate()
    {
        let weighted_odd = weight * odd_value;
        evaluations[index] = even_value + weighted_odd;
        evaluations[index + size / 2] = even_value - weighted_odd;
        weight *= omega;
    }
    evaluations
}

fn inverse_radix2_ntt<F: Field>(evaluations: &[F], omega: F) -> Vec<F> {
    // 逆变换沿用同一蝶形，换成逆单位根，再把每项乘以域中的 N⁻¹。
    let inverse_root = omega.inverse().expect("单位根非零");
    let scale = F::from(evaluations.len() as u64)
        .inverse()
        .expect("变换长度在域中可逆");
    let mut coefficients = radix2_ntt(evaluations, inverse_root);
    for coefficient in &mut coefficients {
        *coefficient *= scale;
    }
    coefficients
}

// 返回乘积模 t^size − 1 的系数。长度足够时，结果就是完整乘积，末尾可能补有零。
fn multiply_via_ntt<F: FftField>(left: &[F], right: &[F], size: usize) -> Vec<F> {
    assert!(
        left.len() <= size && right.len() <= size,
        "变换长度须容纳两组输入"
    );
    let omega = F::get_root_of_unity(size as u64).expect("域支持这个变换长度");
    let [left_values, right_values] = [left, right].map(|coefficients| {
        let mut padded = coefficients.to_vec();
        padded.resize(size, F::ZERO);
        radix2_ntt(&padded, omega)
    });
    // 也可用 EvaluationDomain::mul_polynomials_in_evaluation_domain 对同一求值域上的两组值逐项相乘。
    let product_values: Vec<_> = left_values
        .into_iter()
        .zip(right_values)
        .map(|(left_value, right_value)| left_value * right_value)
        .collect();
    inverse_radix2_ntt(&product_values, omega)
}

fn format_values(elements: &[F17]) -> String {
    let values = elements
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    format!("[{values}]")
}

// 练习（先手算，再修改断言，最后运行核对）
// 1. 另取 [1, 1, 0, 0] 做四点 NTT，预测 1 + t 在 1 和 −1 处的求值。
// 2. 暂时去掉 INTT 的缩放，手算四点例子得到的系数。
// 3. 用四点域计算 f(t)·(1 + t)，用系数展开核对结果并判断是否回绕。
//
// 接口练习
// 在 main 中另写两次 Radix2EvaluationDomain::<F17>::new 调用，参数分别取 5 和 17。
// 对返回的 Option 做模式匹配，用 size() 核对可构造的域大小，并解释何时得到 None。
//
// 第 A08 课会用多项式求值生成 RS 码字，再从部分已知求值插值恢复消息。
