// 第 A08a 课　RS 编码与擦除恢复
// 运行：cargo run --example A08a_reed_solomon_encoding
// 前置：第 A04a 课的矩阵向量乘法和第 A05b 课的拉格朗日插值。
// 目标：用两种方法生成 Reed–Solomon 码 RS(5, 3) 的码字，再从三个正确符号恢复消息。
// 先想：五个符号中已知哪两个丢失，剩下三个能恢复消息吗？
//
// 预期输出（不含 Cargo 提示）
// 消息系数 = [1, 2, 3]
// 多项式求值码字 = [1, 6, 17, 34, 57]
// 生成矩阵编码与多项式求值一致
// 擦除下标 1 和 3 后，恢复的消息系数 = [1, 2, 3]
// 恢复的完整码字 = [1, 6, 17, 34, 57]
// 只剩两个符号时无法唯一恢复

#[path = "../shared/display.rs"]
mod display;
#[path = "../shared/reed_solomon.rs"]
mod reed_solomon;

use ark_bls12_381::Fr;
use ark_ff::Field;
use display::format_elements;
use reed_solomon::{CODEWORD_LENGTH, MESSAGE_LENGTH, encode_rs};

fn main() {
    // 1. 消息 [1, 2, 3] 表示 f(t) = 1 + 2t + 3t²。encode_rs 的实现见上方模块。
    // 在五个互异点按顺序求值。码字的第 i 个符号对应 points[i]。
    let message = [1_u64, 2, 3].map(Fr::from);
    let points = [0_u64, 1, 2, 3, 4].map(Fr::from);
    let codeword = encode_rs(&message, &points);
    assert_eq!(codeword, [1_u64, 6, 17, 34, 57].map(Fr::from));
    println!("消息系数 = {}", format_elements(&message));
    println!("多项式求值码字 = {}", format_elements(&codeword));

    // 2. Vandermonde 生成矩阵的第 i 行是 [1, points[i], points[i]²]。
    // 库对照。用 Field::sum_of_products 计算这一行与消息系数的点积，
    // 并导入 ark_poly::{DenseUVPolynomial, Polynomial, univariate::DensePolynomial}。
    // 用 Polynomial::evaluate 得到的 f(points[i]) 核对同一个码字符号。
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
        format_elements(&recovered),
    );
    println!("恢复的完整码字 = {}", format_elements(&restored_codeword));

    // 4. 再擦除一个符号，只剩两个点。两个求值条件不足以确定全部三个系数。
    let remaining = received.iter_mut().find(|symbol| symbol.is_some());
    *remaining.expect("应当还有三个符号") = None;
    assert_eq!(recover_from_erasures(&points, &received), None);
    println!("只剩两个符号时无法唯一恢复");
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

// 练习（先手算，再修改并运行核对）
// 1. 改成擦除下标 0 和 4，检查得到的消息和码字。
// 2. 将最高次项系数改成 0，更新预期码字的断言，核对插值后得到的三个系数。
// 3. 擦除两个已知位置后，再改动一个保留符号。比较恢复结果与原消息，
//    说明为什么三个点仍可插值，以及为什么此时恢复的结果可能错误。
//
// 接口练习
// 导入 ark_poly::{DenseUVPolynomial, Polynomial, univariate::DensePolynomial}。
// 用 Polynomial::evaluate 在被擦除的两个点上计算恢复多项式的值，逐一核对原码字。
