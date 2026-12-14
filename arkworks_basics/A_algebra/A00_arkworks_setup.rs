// 第 A00 课　项目入门
// 运行：cargo run --example A00_arkworks_setup
// 前置： Rust 的变量、整数和函数，以及在终端运行 Cargo 命令的方法。
// 目标：运行一个 Cargo 示例，构造两个 Fr 元素并核对它们的和。
// 先想：Fr::from(3_u64) 与 3_u64 的类型相同吗？
//
// 预期输出（不含 Cargo 提示）
// Fr 加法：3 + 4 = 7

// Cargo.toml 中的依赖名是 `ark-bls12-381`，在 Rust 路径中写作 `ark_bls12_381`。
// Fr 表示 BLS12-381 的标量域。有限域运算相关的 trait 由 `ark-ff` 提供。
use ark_bls12_381::Fr;

fn main() {
    // 用 Fr::from 把两个 u64 转换为域元素。加法按 Fr 的模数取模。
    let left = Fr::from(3_u64);
    let right = Fr::from(4_u64);
    let sum = left + right;

    // 用同一个域中的 7 核对结果。断言失败时会显示比较的两个值。
    assert_eq!(sum, Fr::from(7_u64));
    println!("Fr 加法：{left} + {right} = {sum}");

    // 易错点（编译失败）。取消下一行注释，再用 cargo check --example A00_arkworks_setup 检查。
    // let invalid_sum = left + 4_u64;
    // 普通整数要先转换成 Fr，才能和这里的域元素相加。
}

// 练习（先预测，再修改、运行核对）
// 1. 把右操作数改成 8，先修正断言中的预期值，再运行示例。
// 2. 用乘法替换加法，同时更新断言和输出，核对结果。
//
// 接口练习
// 用 `Fr::from(8_u32)` 和 `Fr::from(8_u64)` 分别构造域元素。
// 先断言两个结果相等，再各自与 left 相加，核对输入的整数类型是否影响域运算结果。
//
// 第 A01 课会用整数练习模幂、模逆和同余式合并。
