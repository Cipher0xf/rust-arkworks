// 第 01 课：项目入门
// 运行：cargo run --quiet --example 01_arkworks_setup
// 前置：会在项目根目录打开终端，了解 Rust 的变量、整数和函数。
// 目标：找到 Cargo 示例入口，构造两个 Fr 元素并核对它们的和。
//
// 预期输出（不含 Cargo 提示）：
// Fr 加法：3 + 4 = 7

// Cargo.toml 中的依赖写作 ark-bls12-381，Rust 路径使用下划线。
// Fr 是 BLS12-381 的标量域类型。有限域运算相关的 trait 由 ark-ff 提供。
use ark_bls12_381::Fr;

fn main() {
    // 用 Fr::from 把两个 u64 分别转换为域元素。Fr 决定加法使用的模数。
    let left = Fr::from(3_u64);
    let right = Fr::from(4_u64);
    let sum = left + right;

    // 用同一个域中的 7 核对结果。断言失败时，程序会指出预期值和实际值。
    assert_eq!(sum, Fr::from(7_u64));
    println!("Fr 加法：{left} + {right} = {sum}");

    // 易错点（编译失败）。取消下一行注释，再用 cargo check --example 01_arkworks_setup 检查。
    // let invalid_sum = left + 4_u64;
    // 普通整数要先转换成 Fr，才能和这里的域元素相加。
}

// 练习（先预测，再修改、运行核对）
// 1. 把右操作数改成 8，先修正断言中的预期值，再运行示例。
// 2. 用乘法替换加法，同时更新断言和输出，核对结果。
//
// 下一课会用小素数演示模运算，再在 Fr 上检查乘法逆元。
