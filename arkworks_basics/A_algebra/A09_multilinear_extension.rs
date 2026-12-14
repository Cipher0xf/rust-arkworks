// 第 A09 课　多线性扩展（MLE）
// 运行：cargo run --example A09_multilinear_extension
// 前置：第 A05a、A05b 课的多项式求值与插值。
// 目标：按变量对应的二进制位排列布尔点求值，再用逐变量线性插值核对非布尔点上的结果。
// 先想：交换求值表中间两项，会改变哪两个布尔点的值？
//
// 预期输出（不含 Cargo 提示）
// f(0, 0) = 0
// f(1, 0) = 1
// f(0, 1) = 2
// f(1, 1) = 6
// 固定 a = 2 后，b = 0 和 b = 1 的求值为 [2, 10]
// f(2, 3) = 26，手算值 = 26
// 交换中间两项后，f(1, 0) 被解读为 2

use ark_bls12_381::Fr;
use ark_poly::{DenseMultilinearExtension, MultilinearExtension, Polynomial};

fn main() {
    // 1. 给定四个布尔点上的值。每个变量的次数都至多为 1 的多项式中，
    // 恰有一个与这组值一致。这个例子对应 f(a, b) = a + 2b + 3ab。
    // ark-poly 把第一个变量 a 放在整数下标的最低位，下标从 0 起算，计算式为 a + 2b。
    // 因此下标 1 对应 f(1, 0)，下标 2 对应 f(0, 1)。
    let boolean_points = [[0_u64, 0], [1, 0], [0, 1], [1, 1]];
    let evaluations = [0_u64, 1, 2, 6].map(Fr::from);
    let mle = DenseMultilinearExtension::from_evaluations_slice(2, &evaluations);

    for ([a, b], expected) in boolean_points.into_iter().zip(evaluations) {
        let point = vec![Fr::from(a), Fr::from(b)];
        let result = mle.evaluate(&point);
        assert_eq!(result, expected);
        println!("f({a}, {b}) = {result}");
    }

    // 2. 分别固定 b = 0 和 b = 1，沿 a 插值，得到 f(2, 0) 和 f(2, 1)。
    let [f00, f10, f01, f11] = evaluations;
    let a = Fr::from(2_u64);
    let b = Fr::from(3_u64);
    let at_b0 = linear_interpolate(f00, f10, a);
    let at_b1 = linear_interpolate(f01, f11, a);

    // 库对照。MultilinearExtension::fix_variables 按变量顺序固定前缀。
    // 固定 a 后，to_evaluations 返回按 b = 0、b = 1 排列的两个值。
    let fixed = mle.fix_variables(&[a]);
    assert_eq!(fixed.to_evaluations(), vec![at_b0, at_b1]);
    println!("固定 a = {a} 后，b = 0 和 b = 1 的求值为 [{at_b0}, {at_b1}]");

    // 3. 用 f(2, 0) 和 f(2, 1) 沿 b 插值，算出 f(2, 3)。求值输入应为两个坐标 [a, b]。
    let manual = linear_interpolate(at_b0, at_b1, b);
    let result = mle.evaluate(&vec![a, b]);
    assert_eq!(fixed.evaluate(&vec![b]), result);
    assert_eq!(result, manual);
    assert_eq!(result, Fr::from(26_u64));
    println!("f({a}, {b}) = {result}，手算值 = {manual}");

    // 若按 (0, 0)、(0, 1)、(1, 0)、(1, 1) 的顺序填写表，
    // 构造函数也会接收四个值，但会把中间两个布尔点的值互换。
    let mut swapped = evaluations;
    swapped.swap(1, 2);
    let reordered = DenseMultilinearExtension::from_evaluations_slice(2, &swapped);
    let wrong_value = reordered.evaluate(&vec![Fr::from(1_u64), Fr::from(0_u64)]);
    assert_eq!(wrong_value, f01);
    assert_ne!(wrong_value, f10);
    println!("交换中间两项后，f(1, 0) 被解读为 {wrong_value}");
}

// 教学实现。用 0 和 1 处的值恢复一次多项式，并在任意域元素 t 处求值。
// 完整求值可用 `Polynomial::evaluate`，固定前几个变量可用 `MultilinearExtension::fix_variables`。
fn linear_interpolate(at_zero: Fr, at_one: Fr, t: Fr) -> Fr {
    at_zero + t * (at_one - at_zero)
}

// 练习（先手算，再改代码运行）
// 1. 将非布尔点换成 (3, 2)，核对先固定 a 再沿 b 插值所得的结果。
// 2. 把 f(1, 1) 从 6 改成 7，比较非布尔点 (2, 3) 处的新旧求值。
// 3. 在手算表达式中给 f 加上 a(a − 1)，比较四个布尔点和 (2, 3) 处的求值，说明多线性条件对唯一性的作用。
//
// 接口练习
// 用 fix_variables(&[a, b]) 一次固定两个变量。预测 to_evaluations 返回几个值，
// 再用断言核对表中的值是否等于 evaluate(&vec![a, b])。
//
// 第 Z13 课对这四个布尔点求和，并用随机挑战点上的求值核对声明。
