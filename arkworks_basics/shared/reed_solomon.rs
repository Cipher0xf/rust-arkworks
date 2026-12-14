//! A08a 生成码字，A08b 用同一个编码器检查纠错结果。
use ark_bls12_381::Fr;
use ark_poly::{DenseUVPolynomial, Polynomial, univariate::DensePolynomial};

pub(crate) const MESSAGE_LENGTH: usize = 3;
pub(crate) const CODEWORD_LENGTH: usize = 5;

// 消息依次给出常数项、一次项、二次项。第 i 个符号是 f(points[i])。
// 调用者选取五个互异点，解码时保持相同顺序。
pub(crate) fn encode_rs(
    message: &[Fr; MESSAGE_LENGTH],
    points: &[Fr; CODEWORD_LENGTH],
) -> [Fr; CODEWORD_LENGTH] {
    let polynomial = DensePolynomial::from_coefficients_slice(message);
    points.map(|point| polynomial.evaluate(&point))
}
