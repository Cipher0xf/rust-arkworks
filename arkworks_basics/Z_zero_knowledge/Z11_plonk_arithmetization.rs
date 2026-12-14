// 第 Z11 课　PLONK 算术化
// 运行：cargo run --example Z11_plonk_arithmetization
// 前置：第 A07a 课的求值域与逆变换、第 Z06 课的平方约束。
// 目标：用选择器指定每一行的门，用置换表达复制约束，分别检查两类关系。
// 先想：1 × 9 = 9 成立，为什么这组导线值不能表示同一个 x 自乘？
//
// 预期输出（不含 Cargo 提示）
// x = 3，y = 9，乘法门：true，公开输入门：true，复制：true
// 两个乘数不同，乘法门：true，公开输入门：true，复制：false
// 跨行换掉乘积，乘法门：true，公开输入门：true，复制：false
// 仅改 y 为 10，乘法门：true，公开输入门：false，复制：true

use ark_bls12_381::Fr;
use ark_ff::{AdditiveGroup, Field, Zero};
use ark_poly::{
    DenseUVPolynomial, EvaluationDomain, Polynomial, Radix2EvaluationDomain,
    univariate::DensePolynomial,
};

// 两行、三列的教学模型。每行的 a、b、c 是导线值，选择器由电路固定。
// 行    a      b      c     乘法选择器  公开输入选择器     开启的门等式
// 0     x      x      p          1            0           a · b − c = 0
// 1     p      0      0          0            1           y − a = 0
// 两个 x 和两个 p 各占不同位置，要额外检查相同字母的两个位置是否取值一致。
fn main() {
    // 每组依次给出 [a₀, b₀, c₀, a₁]，第二行未使用的 b₁、c₁ 固定为 0。
    let cases = [
        ("x = 3，y = 9", [3, 3, 9, 9], 9, [true, true, true]),
        ("两个乘数不同", [1, 9, 9, 9], 9, [true, true, false]),
        ("跨行换掉乘积", [2, 2, 4, 9], 9, [true, true, false]),
        ("仅改 y 为 10", [3, 3, 9, 9], 10, [true, false, true]),
    ];

    for (label, cells, public_y, expected) in cases {
        let [a, b, c, next_a] = cells.map(Fr::from);
        let y = Fr::from(public_y);

        // 1. 逐行代入。前两种反例都能通过两个门，门本身看不到接线要求。
        let multiply = a * b == c;
        let public = next_a == y;
        assert_eq!(
            gate_polynomial_vanishes([a, b, c, next_a], y),
            multiply && public
        );

        // 2. 按行给位置编号 0 到 5。置换交换 0↔1 和 2↔3，未用的位置映回自身。
        // 这里能直接查看所有导线。Z12 会通过置换论证检查同样的复制要求。
        let wires = [a, b, c, next_a, Fr::ZERO, Fr::ZERO];
        let sigma = [1, 0, 3, 2, 4, 5];
        let copies = sigma.iter().enumerate().all(|(i, &j)| wires[i] == wires[j]);
        assert_eq!(copies, a == b && c == next_a);
        assert_eq!([multiply, public, copies], expected);
        println!("{label}，乘法门：{multiply}，公开输入门：{public}，复制：{copies}");
    }
}

// 3. 把两行放到 H = {1, −1} 上。逆变换将每一列的两个值插值成次数至多为 1 的多项式。
fn gate_polynomial_vanishes([a, b, c, next_a]: [Fr; 4], y: Fr) -> bool {
    let domain = Radix2EvaluationDomain::<Fr>::new(2).expect("Fr 支持两点域");
    let column = |values: [Fr; 2]| DensePolynomial::from_coefficients_vec(domain.ifft(&values));
    let left = column([a, next_a]);
    let right = column([b, Fr::ZERO]);
    let output = column([c, Fr::ZERO]);
    let q_mul = column([Fr::ONE, Fr::ZERO]);
    let q_public = column([Fr::ZERO, Fr::ONE]);

    // 门多项式 N = q_mul · (left · right − output) + q_public · (y − left)。
    // 先插值再相乘，保留乘积的高次项。只在 H 上逐点相乘会丢失商的信息。
    let product_error = &left.naive_mul(&right) - &output;
    let public_error = &DensePolynomial::from_coefficients_slice(&[y]) - &left;
    let gate = &q_mul.naive_mul(&product_error) + &q_public.naive_mul(&public_error);
    assert_eq!(gate.evaluate(&Fr::ONE), a * b - c);
    assert_eq!(gate.evaluate(&-Fr::ONE), y - next_a);

    // 两行门都通过，恰好等价于 Z_H(t) = t² − 1 整除 N(t)。这里尚未加入复制约束。
    let (quotient, remainder) = gate.divide_by_vanishing_poly(domain);
    assert_eq!(&quotient.mul_by_vanishing_poly(domain) + &remainder, gate);
    remainder.is_zero()
}

// 练习
// 1. 让两个乘数都为 4，但保持 c₀ = a₁ = y = 9。预测哪一项失败。
// 2. 把置换改成恒等置换。两个复制反例会怎样？保留手写等式的断言来发现遗漏。
//
// 接口练习
// 对正确赋值，调用 domain.evaluate_vanishing_polynomial(Fr::from(2))，
// 核对 N(2) = Z_H(2) · quotient(2)。域外一个点的检查与多项式恒等有何区别？
