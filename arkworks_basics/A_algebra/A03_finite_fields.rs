// 第 A03 课：有限域
// 运行：cargo run --example A03_finite_fields
// 前置：第 A00 课的 Fr 和 Cargo 示例，第 A01 课的整数模运算，以及 Rust 的 Option。
// 目标：能解释质数模运算、域元素的乘法逆元，以及为何求逆返回 Option。
//
// 预期输出（不含 Cargo 提示）：
// 模 7 加法：(6 + 3) mod 7 = 2
// Fr 回绕：(p - 1) + 1 等于 0：true
// Fr 平方：3² = 9
// Fr 乘法逆元：3 × 3⁻¹ = 1
// Fr 中 0 的逆元：None

use ark_bls12_381::Fr;
use ark_ff::{AdditiveGroup, Field};

fn main() {
    // 1. 先用小质数看清模运算。模 7 的标准代表元是 0 到 6。
    // 这里的整数取余用来手算参照。下面的 Fr 运算由 arkworks 自动取模。
    let remainder = (6 + 3) % 7;
    assert_eq!(remainder, 2);
    println!("模 7 加法：(6 + 3) mod 7 = {remainder}");

    // Fr 的模数是 BLS12-381 标量域的质数 p。负一的标准代表元是 p - 1。
    let last_residue = -Fr::ONE;
    let wraps_to_zero = last_residue + Fr::ONE == Fr::ZERO;
    assert!(wraps_to_zero);
    println!("Fr 回绕：(p - 1) + 1 等于 0：{wraps_to_zero}");

    // 2. 从小整数构造域元素。3² 小于 p，因此这次运算的代表元仍是 9。
    let x = Fr::from(3_u64);
    let y = x.square();
    assert_eq!(y, x * x);
    assert_eq!(y, Fr::from(9_u64));
    println!("Fr 平方：3² = {y}");

    // 3. 非零域元素有唯一的乘法逆元。域里的除法等价于乘以分母的逆元。
    // inverse() 属于 Field trait。这里已知 x 取 3，所以可以用 expect 取出逆元。
    let inverse = x.inverse().expect("3 在 Fr 中有乘法逆元");
    let product = x * inverse;
    assert_eq!(product, Fr::ONE);
    assert_eq!(y * inverse, x);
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
// 1. 用最后一个代表元与 Fr::from(2_u64) 相加，预测结果，补一条断言。
// 2. 在 Fr 上求解 2x = 3，再用乘法把解代回等式核对。
// 3. 将逆元练习的输入改为变量，用 match 分别处理 Some(逆元) 与 None。
//
// 第 A04 课会用域元素组成矩阵，并在高斯消元中对主元求逆。
