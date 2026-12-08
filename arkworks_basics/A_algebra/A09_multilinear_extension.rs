// 第 A09 课 多线性扩展（MLE）
// 在仓库根目录运行 cargo run --quiet --example A09_multilinear_extension
// 前置知识是第 A05a、A05b 课的多项式求值与插值。
// 学习目标是按位次组织布尔点的求值表，再用线性插值核对非布尔点上的结果。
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
    // ark-poly 以第一个变量 a 为最低位，下标是 a + 2b。
    // 因此第 1 项是 f(1, 0)，第 2 项才是 f(0, 1)，下标从 0 起算。
    let corners = [[0_u64, 0], [1, 0], [0, 1], [1, 1]];
    let table = [0_u64, 1, 2, 6].map(Fr::from);
    let mle = DenseMultilinearExtension::from_evaluations_slice(2, &table);

    for ([a, b], expected) in corners.into_iter().zip(table) {
        let point = vec![Fr::from(a), Fr::from(b)];
        let result = mle.evaluate(&point);
        assert_eq!(result, expected);
        println!("f({a}, {b}) = {result}");
    }

    // 2. 先沿 a 插值。在 b = 0 和 b = 1 两行分别令 a = 2。
    let [f00, f10, f01, f11] = table;
    let a = Fr::from(2_u64);
    let b = Fr::from(3_u64);
    let at_b0 = interpolate(f00, f10, a);
    let at_b1 = interpolate(f01, f11, a);

    // fix_variables 从第一个变量开始固定。剩余求值表按 b = 0、b = 1 排列。
    let fixed = mle.fix_variables(&[a]);
    assert_eq!(fixed.to_evaluations(), vec![at_b0, at_b1]);
    println!("固定 a = {a} 后，b = 0 和 b = 1 的求值为 [{at_b0}, {at_b1}]");

    // 3. 再沿 b 插值。注意输入 [a, b] 的长度对应构造时指定的两个变量。
    let manual = interpolate(at_b0, at_b1, b);
    let result = mle.evaluate(&vec![a, b]);
    assert_eq!(result, manual);
    assert_eq!(result, Fr::from(26_u64));
    println!("f({a}, {b}) = {result}，手算值 = {manual}");

    // 易错点。若按 (0,0)、(0,1)、(1,0)、(1,1) 的顺序填写表，
    // 构造函数也会接收四个值，但会把中间两个布尔点的值互换。
    let mut swapped = table;
    swapped.swap(1, 2);
    let reordered = DenseMultilinearExtension::from_evaluations_slice(2, &swapped);
    let wrong_value = reordered.evaluate(&vec![Fr::from(1_u64), Fr::from(0_u64)]);
    assert_eq!(wrong_value, f01);
    assert_ne!(wrong_value, f10);
    println!("交换中间两项后，f(1, 0) 被解读为 {wrong_value}");
}

// 经过 (0, at_zero) 和 (1, at_one) 的直线在 t 处的值。手写两点插值用于核对逐变量折叠。
// 完整求值可用 ark_poly::Polynomial::evaluate，固定前几个变量可用 MultilinearExtension::fix_variables。
fn interpolate(at_zero: Fr, at_one: Fr, t: Fr) -> Fr {
    at_zero + t * (at_one - at_zero)
}

// 练习（先手算，再改代码运行）
// 1. 将非布尔点换成 (3, 2)，核对先固定 a 再沿 b 插值所得的结果。
// 2. 把 f(1, 1) 从 6 改成 7，比较非布尔点 (2, 3) 处的新旧求值。
// 3. 在 f 上加 a(a − 1)，比较四个布尔点和 (2, 3) 的结果，观察多线性条件为何影响唯一性。
//
// 后面的 sum-check 课会对这四个布尔点求和，并用随机点上的求值核对声明。
