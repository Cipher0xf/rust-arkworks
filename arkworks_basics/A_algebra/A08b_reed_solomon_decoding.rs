// 第 A08b 课　RS 错误定位与纠正
// 运行：cargo run --example A08b_reed_solomon_decoding
// 前置：第 A08a 课的 RS 编码、第 A04b 课的消元和第 A05b 课的带余除法。
// 目标：用 Welch–Berlekamp 算法定位并纠正 RS(5, 3) 码字中的一处未知位置错误。
// 先想：同一个码为什么能恢复两处擦除，却只保证纠正一处未知错误？
//
// 预期输出（不含 Cargo 提示）
// 纠正下标 2 的错误，恢复的消息系数 = [1, 2, 3]
// 纠正后的完整码字 = [1, 6, 17, 34, 57]
// 原始码字解码成功，错误下标 = None

#[path = "../shared/display.rs"]
mod display;
#[path = "../shared/linear_system.rs"]
mod linear_system;
#[path = "../shared/reed_solomon.rs"]
mod reed_solomon;

use ark_bls12_381::Fr;
use ark_ff::{AdditiveGroup, Field, Zero};
use ark_poly::{
    DenseUVPolynomial, Polynomial,
    univariate::{DenseOrSparsePolynomial, DensePolynomial},
};
use display::format_elements;
use linear_system::{LinearSolution, solve};
use reed_solomon::{CODEWORD_LENGTH, MESSAGE_LENGTH, encode_rs};

fn main() {
    // 沿用 A08a 的消息、取样点与码字。解码器只接收取样点和收到的五个值。
    let message = [1_u64, 2, 3].map(Fr::from);
    let points = [0_u64, 1, 2, 3, 4].map(Fr::from);
    let codeword = encode_rs(&message, &points);
    assert_eq!(codeword, [1_u64, 6, 17, 34, 57].map(Fr::from));

    // 1. 遇到未知位置的错误时，解码器仍收到完整的五个值。
    // 两个不同的至多二次多项式最多在两个点上取值相同，因此两条码字至少相差三项。
    // 与接收向量最多相差一项的码字至多有一条，所以一处错误可以唯一纠正。
    let mut corrupted = codeword;
    corrupted[2] += Fr::ONE;
    let corrected = decode_up_to_one_error(&points, &corrupted).expect("应能纠正一处错误");
    let corrected_index = corrected.corrected_index.expect("应能定位改动的位置");
    assert_eq!(corrected_index, 2);
    assert_eq!(corrected.message, message);
    let corrected_codeword = encode_rs(&corrected.message, &points);
    assert_eq!(corrected_codeword, codeword);
    println!(
        "纠正下标 {corrected_index} 的错误，恢复的消息系数 = {}",
        format_elements(&corrected.message)
    );
    println!(
        "纠正后的完整码字 = {}",
        format_elements(&corrected_codeword)
    );

    // 2. 没有错误时，错误定位多项式不唯一，但解码后的消息仍然唯一。
    let clean = decode_up_to_one_error(&points, &codeword).expect("原始码字应能解码");
    assert_eq!(clean.message, message);
    assert_eq!(clean.corrected_index, None);
    println!("原始码字解码成功，错误下标 = {:?}", clean.corrected_index);

    // 3. 这组两处改动的值找不到距离至多为 1 的码字。其他两处错误的例子见练习 2。
    let mut two_changes = codeword;
    two_changes[0] += Fr::ONE;
    two_changes[1] += Fr::ONE;
    assert!(decode_up_to_one_error(&points, &two_changes).is_none());
}

struct DecodedMessage {
    message: [Fr; MESSAGE_LENGTH],
    corrected_index: Option<usize>,
}

// 教学实现。用 Welch–Berlekamp 解码至多一处错误的接收值。
// 消元复用第 A04b 课，带余除法和重新编码中的多项式求值调用 ark-poly。
fn decode_up_to_one_error(
    points: &[Fr; CODEWORD_LENGTH],
    received: &[Fr; CODEWORD_LENGTH],
) -> Option<DecodedMessage> {
    // 这里的 RS 码需要五个互异的取样点。
    if points
        .iter()
        .enumerate()
        .any(|(i, point)| points[..i].contains(point))
    {
        return None;
    }

    // Welch–Berlekamp 将未知量设为 E(t) = t + e 和 N(t) = f(t) · E(t)。
    // E 在错误点取零。其他点满足 f(x) = y，因此五个点都满足 N(x) = y · E(x)。
    // 按 [n0, n1, n2, n3, e] 排列未知系数，单行方程是
    // n0 + n1·x + n2·x² + n3·x³ − y·e = y·x。
    let matrix = std::array::from_fn(|row| {
        let point = points[row];
        let square = point.square();
        [Fr::ONE, point, square, square * point, -received[row]]
    });
    let rhs: [Fr; CODEWORD_LENGTH] = std::array::from_fn(|row| received[row] * points[row]);
    let (rank, solution) = solve(matrix, rhs);
    let [n0, n1, n2, n3, e] = match solution {
        LinearSolution::Unique(solution) => solution,
        LinearSolution::Multiple {
            particular,
            nullspace_basis,
        } => {
            // 无错误时任意首一的一次 E(t) 都可用，任取一个解来做除法。
            debug_assert_eq!(rank + nullspace_basis.len(), CODEWORD_LENGTH);
            particular
        }
        LinearSolution::None => return None,
    };

    // 用带余除法找回 f。要求 E 整除 N，且商的次数小于消息长度 3。
    let numerator = DensePolynomial::from_coefficients_slice(&[n0, n1, n2, n3]);
    let locator = DensePolynomial::from_coefficients_slice(&[e, Fr::ONE]);
    let (polynomial, remainder) = DenseOrSparsePolynomial::from(&numerator)
        .divide_with_q_and_r(&DenseOrSparsePolynomial::from(&locator))?;
    if !remainder.is_zero() || polynomial.degree() >= MESSAGE_LENGTH {
        return None;
    }
    let mut message = [Fr::ZERO; MESSAGE_LENGTH];
    let coefficients = polynomial.coeffs();
    message[..coefficients.len()].copy_from_slice(coefficients);

    // 重新编码确定错误的位置。遇到第二处差异时，拒绝这个候选码字。
    let reencoded = encode_rs(&message, points);
    let mut differences = reencoded
        .iter()
        .zip(received)
        .enumerate()
        .filter_map(|(index, (expected, actual))| (expected != actual).then_some(index));
    let corrected_index = differences.next();
    if differences.next().is_some() {
        return None;
    }
    Some(DecodedMessage {
        message,
        corrected_index,
    })
}

// 练习（先手算，再修改并运行核对）
// 1. 把单个错误移到其他下标，检查重新编码能否找出该位置。
// 2. 令 g(t) = f(t) + (t − 2)(t − 3)，把下标 0 和 1 的接收值替换为 g 对应的求值。
//    计算接收值与两条码字的差异，预测解码后的消息并核对。
//
// 接口练习
// 用 DensePolynomial 构造 E(t) = t − points[2] 和 N(t) = f(t)·E(t)。
// 调用 divide_with_q_and_r 核对商和余式，再将被除式改成 N(t) + 1，观察余式如何变化。
