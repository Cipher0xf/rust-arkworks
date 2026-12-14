// 第 A04a 课　有限域向量与矩阵
// 运行：cargo run --example A04a_field_matrices
// 前置：第 A03 课的有限域运算，以及 Rust 的数组和泛型。
// 目标：从逐项乘加得到点积，再按行计算矩阵与向量的乘积。
// 先想：两行三列的矩阵要乘几维向量？结果有几个分量？
//
// 预期输出（不含 Cargo 提示）
// 第一行与 x 的点积 = 5
// Ax = [5, 23]
// 2×3 矩阵与三维向量的乘积 = [8, 16]

use ark_bls12_381::Fr;
use ark_ff::Field;

fn main() {
    // 1. A 的第 i 行与 x 的点积给出 Ax 的第 i 个分量。
    let matrix = [[0, 1], [2, 3]].map(|row| row.map(Fr::from));
    let x = [4, 5].map(Fr::from);
    let rhs = [5, 23].map(Fr::from);
    let first_component = dot_product(&matrix[0], &x);
    // 库对照。Field::sum_of_products 对同长度的两个数组逐项相乘并求和。
    assert_eq!(Fr::sum_of_products(&matrix[0], &x), first_component);
    assert_eq!(first_component, rhs[0]);
    println!("第一行与 x 的点积 = {first_component}");

    // 2. 第二行给出 2·4 + 3·5 = 23。下一课将只给出 A 和右端向量 b，反求 x。
    let product = matrix_vector_product(&matrix, &x);
    assert_eq!(product, rhs);
    println!("Ax = [{}, {}]", product[0], product[1]);

    // 3. 列数决定输入长度，行数决定输出长度。第二行是第一行的两倍。
    let rectangular = [[0, 1, 2], [0, 2, 4]].map(|row| row.map(Fr::from));
    let vector = [1, 2, 3].map(Fr::from);
    let result = matrix_vector_product(&rectangular, &vector);
    assert_eq!(result, [8, 16].map(Fr::from));
    println!("2×3 矩阵与三维向量的乘积 = [{}, {}]", result[0], result[1]);

    // 易错点。启用反例后执行 cargo check --example A04a_field_matrices，再恢复注释。
    // let _bad = matrix_vector_product(&matrix, &[Fr::from(1)]);
    // 编译失败，因为长度为 1 的向量无法与列数为 2 的矩阵相乘。
}

// 手写点积是为了看清逐项乘加。可直接用 ark_ff::Field::sum_of_products(left, right)。
// const N 是编译时确定的长度，两个数组共享同一个 N。
fn dot_product<F: Field, const N: usize>(left: &[F; N], right: &[F; N]) -> F {
    let mut sum = F::ZERO;
    for (&left_entry, &right_entry) in left.iter().zip(right) {
        sum += left_entry * right_entry;
    }
    sum
}

// 大数组包含 ROWS 行，每行是一个有 COLS 个元素的小数组。
fn matrix_vector_product<F: Field, const ROWS: usize, const COLS: usize>(
    matrix: &[[F; COLS]; ROWS],
    vector: &[F; COLS],
) -> [F; ROWS] {
    std::array::from_fn(|row| dot_product(&matrix[row], vector))
}

// 练习（先手算，再修改断言，最后运行核对）
// 1. 交换 matrix 的两行，预测并核对输出两个分量的顺序。
// 2. 将 vector 的第一个分量改成 5，解释为什么乘积不变。
//
// 接口练习
// 用 map 和 Fr::sum_of_products 计算 rectangular 与 [1, 1, 1] 的乘积，
// 再用 matrix_vector_product 核对。将库调用的第二个数组改成两个元素，观察编译器如何报出长度差异。
