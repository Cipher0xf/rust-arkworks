// 第 A03 课　有限域
// 运行：cargo run --example A03_finite_fields
// 前置：第 A00 课的 Fr 和 Cargo 示例、第 A01 课的整数模运算，以及 Rust 的 Option。
// 目标：用模素数的运算理解素域，计算乘法逆元，并用 Option 区分求逆的结果。
// 先想：3 和 0 调用 inverse() 时，返回值有什么不同？
//
// 预期输出（不含 Cargo 提示）
// 模 7 加法：(6 + 3) mod 7 = 2
// Fr 模加法：(r − 1) + 1 等于 0：true
// Fr 平方：3² = 9
// Fr 乘法逆元：3 × 3⁻¹ = 1
// Fr 中 0 的逆元：None

use ark_bls12_381::Fr;
use ark_ff::{AdditiveGroup, Field};

fn main() {
    // 1. 7 是素数，模 7 的剩余类构成素域 F₇，标准代表元是 0 到 6。
    // 先用整数取余核对加法。下面的 Fr 运算由 arkworks 自动取模。
    let remainder = (6 + 3) % 7;
    assert_eq!(remainder, 2);
    println!("模 7 加法：(6 + 3) mod 7 = {remainder}");

    // Fr 的模数是 BLS12-381 标量域的素数 r。负一的标准代表元是 r − 1。
    let minus_one = -Fr::ONE;
    let sum_is_zero = minus_one + Fr::ONE == Fr::ZERO;
    assert!(sum_is_zero);
    println!("Fr 模加法：(r − 1) + 1 等于 0：{sum_is_zero}");

    // 2. 从小整数构造域元素。3² 小于 r，所得域元素的标准代表元是 9。
    // 库对照。Field::square() 用于平方，Field::pow 可以计算一般幂。
    let x = Fr::from(3_u64);
    let square = x.square();
    assert_eq!(square, x * x);
    assert_eq!(square, x.pow([2_u64]));
    assert_eq!(square, Fr::from(9_u64));
    println!("Fr 平方：3² = {square}");

    // 平方关系不唯一确定见证。Z 组将区分公开的平方值和私有的根。
    assert_ne!(x, -x);
    assert_eq!((-x).square(), square);

    // 3. 非零域元素有唯一的乘法逆元。除以非零元素等价于乘以它的逆元。
    // inverse() 属于 Field trait。这里已知 x 取 3，所以可以用 expect 取出逆元。
    let inverse = x.inverse().expect("3 在 Fr 中有乘法逆元");
    let product = x * inverse;
    assert_eq!(product, Fr::ONE);
    assert_eq!(square * inverse, x);
    println!("Fr 乘法逆元：3 × 3⁻¹ = {product}");

    // 4. 0 乘以任何域元素都得到 0，所以求逆返回 None。
    let zero_inverse = Fr::ZERO.inverse();
    assert_eq!(zero_inverse, None);
    println!("Fr 中 0 的逆元：{zero_inverse:?}");

    // 易错点（每次只取消一组注释，观察结果后恢复注释）
    // A. 编译失败。square() 仍然返回 Fr。知道这个结果恰好是 9，也不能直接赋值给 u64。
    // let square_as_integer: u64 = x.square();

    // B. 运行时 panic。对 None 调用 unwrap() 会中断程序。
    // Fr::ZERO.inverse().unwrap();
}

// 练习（先预测，再改代码运行）
// 1. 将 minus_one 与 Fr::from(2_u64) 相加，预测结果并补一条断言。
// 2. 在 Fr 上求解 2x = 3，再用乘法把解代回等式核对。
// 3. 将逆元练习的输入改为变量，用 match 分别处理 Some(逆元) 与 None。
//
// 接口练习
// 用 Field::pow 计算 3⁵，并与 square.square() * x 核对。
// 再尝试指数 0 和 1，分别断言得到乘法单位元和原来的域元素。
//
// 第 A04a 课用域元素组成矩阵，第 A04b 课在高斯–约当消元中对主元求逆。
