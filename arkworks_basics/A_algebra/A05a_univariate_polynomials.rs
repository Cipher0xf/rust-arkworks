// 第 A05a 课　一元多项式
// 运行：cargo run --example A05a_univariate_polynomials
// 前置：第 A03 课的有限域运算。
// 目标：用系数构造一元多项式，理解系数和求值的区别，并验证多项式相加的结果。
// 先想：[1, 2, 1] 是系数还是三个函数值？代入 3 会得到什么？
//
// 预期输出（不含 Cargo 提示）
// f 的系数 [1, 2, 1]，次数 2
// f(3) = 16，手算值 = 16
// f(0), f(1), f(3) = [1, 4, 16]
// (f + g)(3) = 22

use ark_bls12_381::Fr;
use ark_poly::{DenseUVPolynomial, Polynomial, univariate::DensePolynomial};

fn main() {
    // 1. 按次数从低到高存放系数，下标对应 t 的次数。构造时会去掉最高次端多余的零。
    let coefficients = [1_u64, 2, 1].map(Fr::from);
    let f = DensePolynomial::from_coefficients_slice(&coefficients);
    let [constant, linear, quadratic] = coefficients;

    // from_coefficients_slice 和 coeffs 来自 DenseUVPolynomial，degree 来自 Polynomial。
    assert_eq!(f.coeffs(), &coefficients);
    assert_eq!(f.degree(), 2);
    println!(
        "f 的系数 [{constant}, {linear}, {quadratic}]，次数 {}",
        f.degree()
    );

    // 2. 库对照。f(t) = 1 + 2t + t²。Polynomial::evaluate 接收求值点的引用，返回 f 在该点的值。
    let point = Fr::from(3_u64);
    let value = f.evaluate(&point);
    // 展开的算式只用于手算核对。多项式的一般单点求值直接调用 Polynomial::evaluate。
    let manual = constant + linear * point + quadratic * point * point;
    assert_eq!(value, manual);
    assert_eq!(value, Fr::from(16_u64));
    println!("f({point}) = {value}，手算值 = {manual}");

    // 3. 求值表的位置由选取的点决定。这里第三项对应 t = 3。
    let zero = f.evaluate(&Fr::from(0_u64));
    let one = f.evaluate(&Fr::from(1_u64));
    let evaluations = [zero, one, value];
    assert_eq!(evaluations, [1_u64, 4, 16].map(Fr::from));
    println!("f(0), f(1), f(3) = [{zero}, {one}, {value}]");

    // 易错点。取消下面两行的注释，观察把求值当成系数时为何断言失败，再恢复注释。
    // let misread = DensePolynomial::from_coefficients_slice(&evaluations);
    // assert_eq!(misread, f);

    // 4. g(t) = 3 + t。相加时对齐同次项，得到 4 + 3t + t²。
    let g = DensePolynomial::from_coefficients_slice(&[3_u64, 1].map(Fr::from));
    let sum = &f + &g;
    let sum_value = sum.evaluate(&point);

    assert_eq!(sum.coeffs(), &[4_u64, 3, 1].map(Fr::from));
    assert_eq!(sum_value, value + g.evaluate(&point));
    assert_eq!(sum_value, Fr::from(22_u64));
    println!("(f + g)({point}) = {sum_value}");
}

// 练习（先手算，再修改断言，最后运行核对）
// 1. 把 g 的系数从 [3, 1] 改成 [1, 3]，预测在 t = 3 时两种写法各得到多少。
// 2. 用 [1, 0, 3] 构造 1 + 3t²，说明中间的 0 对应哪一项。
// 3. 计算 f(t) + (-t²)，验证最高次项抵消后，degree() 返回 1。
//
// 接口练习
// 用 from_coefficients_slice 分别传入 [1, 0, 3] 和 [1, 0, 3, 0]，
// 比较 coeffs()、degree() 以及 evaluate(&Fr::from(2_u64)) 的结果。
//
// 第 A05b 课会用插值在指定的次数上界下从求值表恢复系数。
