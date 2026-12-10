// 第 A08 课　Reed–Solomon 码（RS 码）
// 在仓库根目录运行 cargo run --example A08_reed_solomon
// 前置知识是第 A04 课的矩阵向量乘法和消元，以及第 A05b 课的拉格朗日插值和多项式除法。
// 学习目标是用求值和矩阵乘法生成同一码字，从已知位置的擦除中恢复消息，再定位并纠正一处未知位置的错误。
//
// 预期输出（不含 Cargo 提示）
// 消息系数 = [1, 2, 3]
// 多项式求值码字 = [1, 6, 17, 34, 57]
// 生成矩阵编码与多项式求值一致
// 擦除下标 1 和 3 后，恢复的消息系数 = [1, 2, 3]
// 恢复的完整码字 = [1, 6, 17, 34, 57]
// 只剩两个符号时无法唯一恢复
// 纠正下标 2 的错误，恢复的消息系数 = [1, 2, 3]
// 纠正后的完整码字 = [1, 6, 17, 34, 57]
// 原始码字解码成功，错误下标 = None

// 从模块名跳转到 `linalg.rs` 可查看有限域线性方程组的消元实现。
mod linalg;

use ark_bls12_381::Fr;
use ark_ff::{AdditiveGroup, Field, Zero};
use ark_poly::{
    DenseUVPolynomial, Polynomial,
    univariate::{DenseOrSparsePolynomial, DensePolynomial},
};
use linalg::{LinearSolution, solve};

const MESSAGE_LENGTH: usize = 3;
const CODEWORD_LENGTH: usize = 5;

fn main() {
    // 1. 三个消息元素依次是 f(t) = 1 + 2t + 3t² 的常数项、一次项和二次项。
    // 在五个互异点按顺序求值。码字的第 i 个符号对应 points[i]。
    let message = [1_u64, 2, 3].map(Fr::from);
    let points = [0_u64, 1, 2, 3, 4].map(Fr::from);
    let codeword = encode_rs(&message, &points);
    assert_eq!(codeword, [1_u64, 6, 17, 34, 57].map(Fr::from));
    println!("消息系数 = {}", format_symbols(&message));
    println!("多项式求值码字 = {}", format_symbols(&codeword));

    // 2. Vandermonde 生成矩阵的第 i 行是 [1, points[i], points[i]²]。
    // 库对照。用 Field::sum_of_products 计算这一行与消息系数的点积，
    // 并用 Polynomial::evaluate 得到的 f(points[i]) 核对同一个码字符号。
    let generator = points.map(|point| [Fr::ONE, point, point.square()]);
    let matrix_codeword = generator.map(|row| Fr::sum_of_products(&row, &message));
    assert_eq!(matrix_codeword, codeword);
    println!("生成矩阵编码与多项式求值一致");

    // 3. None 表示已知位置的擦除。其余符号正确时，三个互异点上的值确定唯一的至多二次多项式。
    let mut received = codeword.map(Some);
    let erased = [1, 3];
    for index in erased {
        received[index] = None;
    }
    let recovered = recover_from_erasures(&points, &received).expect("应能从三个点恢复消息");
    assert_eq!(recovered, message);
    let restored_codeword = encode_rs(&recovered, &points);
    assert_eq!(restored_codeword, codeword);
    println!(
        "擦除下标 {} 和 {} 后，恢复的消息系数 = {}",
        erased[0],
        erased[1],
        format_symbols(&recovered),
    );
    println!("恢复的完整码字 = {}", format_symbols(&restored_codeword));

    // 4. 再擦除一个符号，只剩两个点。两个求值条件不足以确定全部三个系数。
    let remaining = received.iter_mut().find(|symbol| symbol.is_some());
    *remaining.expect("应当还有三个符号") = None;
    assert_eq!(recover_from_erasures(&points, &received), None);
    println!("只剩两个符号时无法唯一恢复");

    // 5. 遇到未知位置的错误时，解码器仍收到完整的五个值。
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
        format_symbols(&corrected.message)
    );
    println!("纠正后的完整码字 = {}", format_symbols(&corrected_codeword));

    let clean = decode_up_to_one_error(&points, &codeword).expect("原始码字应能解码");
    assert_eq!(clean.message, message);
    assert_eq!(clean.corrected_index, None);
    println!("原始码字解码成功，错误下标 = {:?}", clean.corrected_index);

    // 这组两处改动的值找不到距离至多为 1 的码字。其他两处错误的例子见练习 5。
    let mut two_changes = codeword;
    two_changes[0] += Fr::ONE;
    two_changes[1] += Fr::ONE;
    assert!(decode_up_to_one_error(&points, &two_changes).is_none());
}

fn encode_rs(
    message: &[Fr; MESSAGE_LENGTH],
    points: &[Fr; CODEWORD_LENGTH],
) -> [Fr; CODEWORD_LENGTH] {
    let polynomial = DensePolynomial::from_coefficients_slice(message);
    points.map(|point| polynomial.evaluate(&point))
}

// 教学实现。对互异求值点上的三个正确符号做拉格朗日插值，再取出系数。
// `ark_poly::Evaluations::interpolate` 接收按求值域顺序排列的完整求值表。
// 这里直接对保留下来的三个点做插值。要使用该库接口，需先取得整张有序求值表。
fn recover_from_erasures(
    points: &[Fr; CODEWORD_LENGTH],
    received: &[Option<Fr>; CODEWORD_LENGTH],
) -> Option<[Fr; MESSAGE_LENGTH]> {
    let mut available = points
        .iter()
        .copied()
        .zip(received.iter().copied())
        .filter_map(|(point, symbol)| symbol.map(|value| (point, value)));

    // 过程只需要三个正确的符号。任意一次 next() 取不到时，? 将返回 None。
    let (x0, y0) = available.next()?;
    let (x1, y1) = available.next()?;
    let (x2, y2) = available.next()?;

    // 每个拉格朗日项只在自己的点上贡献对应符号。相加后得到插值多项式的系数。
    let first_term = lagrange_term(x0, y0, x1, x2)?;
    let second_term = lagrange_term(x1, y1, x0, x2)?;
    let third_term = lagrange_term(x2, y2, x0, x1)?;
    Some(std::array::from_fn(|index| {
        first_term[index] + second_term[index] + third_term[index]
    }))
}

fn lagrange_term(point: Fr, value: Fr, other_a: Fr, other_b: Fr) -> Option<[Fr; MESSAGE_LENGTH]> {
    // 这一项是 value · (t − other_a)(t − other_b) / ((point − other_a)(point − other_b))。
    // 展开分子得到 [other_a · other_b, −(other_a + other_b), 1] 三个系数。
    let denominator_inverse = ((point - other_a) * (point - other_b)).inverse()?;
    let scale = value * denominator_inverse;
    Some([other_a * other_b, -(other_a + other_b), Fr::ONE].map(|coefficient| coefficient * scale))
}

struct DecodedMessage {
    message: [Fr; MESSAGE_LENGTH],
    corrected_index: Option<usize>,
}

// 教学实现。用 Welch–Berlekamp 解码至多一处错误的接收值。
// 消元复用第 A04 课，带余除法和重新编码中的多项式求值调用 ark-poly。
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

fn format_symbols(symbols: &[Fr]) -> String {
    let text = symbols.iter().map(ToString::to_string).collect::<Vec<_>>();
    format!("[{}]", text.join(", "))
}

// 练习（先手算，再修改并运行核对）
// 1. 改成擦除下标 0 和 4，检查得到的消息和码字。
// 2. 将最高次项系数改成 0，更新预期码字的断言，核对插值后得到的三个系数。
// 3. 擦除两个已知位置后，再改动一个保留符号。比较恢复结果与原消息，
//    说明为什么三个点仍可插值，以及为什么此时恢复的结果可能错误。
// 4. 把单个错误移到其他下标，检查重新编码能否找出该位置。
// 5. 令 g(t) = f(t) + (t − 2)(t − 3)，把下标 0 和 1 的接收值替换为 g 对应的求值。
//    计算接收值与两条码字的差异，预测解码后的消息并核对。
//
// 接口练习
// 用 DensePolynomial 构造 E(t) = t − points[2] 和 N(t) = f(t)·E(t)。
// 调用 divide_with_q_and_r 核对商和余式，再将被除式改成 N(t) + 1，观察余式如何变化。
