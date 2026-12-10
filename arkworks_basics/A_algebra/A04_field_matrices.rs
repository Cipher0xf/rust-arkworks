// 第 A04 课　有限域向量与矩阵
// 在仓库根目录运行 cargo run --example A04_field_matrices
// 前置知识是第 A03 课的有限域运算，以及 Rust 的数组、泛型与枚举。
// 学习目标是用高斯–约当消元求解 Ax = b，区分唯一解、多个解和无解，并用特解和零空间描述解集。
//
// 预期输出（不含 Cargo 提示）
// 第一行与 x 的点积 = 5
// 唯一解 x = [4, 5]，Ax = [5, 23]，秩 = 2
// 线性相关的行与相容的右端项，多个解，秩 = 1
// 特解满足 Ax₀ = b，零空间的基向量满足 Av = 0
// 线性相关的行与矛盾的右端项，无解，秩 = 1
// 2×3 矩阵的秩 = 1，零空间维数 = 2

// 从模块名跳转到 `linalg.rs` 可查看有限域线性方程组的消元实现。
mod linalg;

use ark_bls12_381::Fr;
use ark_ff::{AdditiveGroup, Field};
use linalg::{LinearSolution, solve};

fn main() {
    // 1. A 的第 i 行与 x 的点积给出 Ax 的第 i 个分量。
    let matrix = [[0, 1], [2, 3]].map(|row| row.map(Fr::from));
    let expected_solution = [4, 5].map(Fr::from);
    let rhs = [5, 23].map(Fr::from);
    let first_component = dot_product(&matrix[0], &expected_solution);
    // 库对照。Field::sum_of_products 对同长度的两个数组逐项相乘并求和。
    assert_eq!(
        Fr::sum_of_products(&matrix[0], &expected_solution),
        first_component
    );
    assert_eq!(first_component, rhs[0]);
    println!("第一行与 x 的点积 = {first_component}");

    // 2. 第一行的首项是 0。先交换两行，再用非零主元消元。
    // 矩阵和向量是由实现了 Copy 的 Fr 元素构成的数组。传入副本后仍可用原方程核对解。
    let (rank, solution) = solve(matrix, rhs);
    let LinearSolution::Unique(solution) = solution else {
        panic!("这个方程组应有唯一解");
    };
    assert_eq!(rank, 2);
    assert_eq!(solution, expected_solution);
    let actual_rhs = matrix_vector_product(&matrix, &solution);
    assert_eq!(actual_rhs, rhs);
    println!(
        "唯一解 x = [{}, {}]，Ax = [{}, {}]，秩 = {rank}",
        solution[0], solution[1], actual_rhs[0], actual_rhs[1],
    );

    // 3. 第二行系数是第一行的两倍。若右端也成两倍，消元后第二行是 0 = 0。
    // 消元给出一个特解 x₀ 和一个零空间基向量 v。解集为 x = x₀ + t·v，t 取域中任意元素。
    let dependent = [[1, 2], [2, 4]].map(|row| row.map(Fr::from));
    let consistent_rhs = [3, 6].map(Fr::from);
    let (rank, solution) = solve(dependent, consistent_rhs);
    let LinearSolution::Multiple {
        particular,
        nullspace_basis,
    } = solution
    else {
        panic!("这个方程组应有多个解");
    };
    assert_eq!(rank, 1);
    assert_eq!(particular, [3, 0].map(Fr::from));
    assert_eq!(
        matrix_vector_product(&dependent, &particular),
        consistent_rhs
    );
    assert_eq!(nullspace_basis, vec![[-2, 1].map(Fr::from)]);
    let direction = nullspace_basis[0];
    assert_eq!(matrix_vector_product(&dependent, &direction), [Fr::ZERO; 2]);

    // 取 t = 1，就得到另一个解 [1, 1]。
    let another = std::array::from_fn(|column| particular[column] + direction[column]);
    assert_eq!(another, [1, 1].map(Fr::from));
    assert_eq!(matrix_vector_product(&dependent, &another), consistent_rhs);
    println!("线性相关的行与相容的右端项，多个解，秩 = {rank}");
    println!("特解满足 Ax₀ = b，零空间的基向量满足 Av = 0");

    // 4. 只改变第二个右端值，令消元后的第二行变成 0 = 1。
    let inconsistent_rhs = [3, 7].map(Fr::from);
    let (rank, solution) = solve(dependent, inconsistent_rhs);
    assert_eq!((rank, solution), (1, LinearSolution::None));
    println!("线性相关的行与矛盾的右端项，无解，秩 = {rank}");

    // 5. 只有第二列有主元。第一、三列对应两个自由变量，所以零空间维数为 3 − 1 = 2。
    let rectangular = [[0, 1, 2], [0, 2, 4]].map(|row| row.map(Fr::from));
    let (rank, solution) = solve(rectangular, consistent_rhs);
    let LinearSolution::Multiple {
        particular,
        nullspace_basis,
    } = solution
    else {
        panic!("这个方程组应有两个自由变量");
    };
    assert_eq!(rank, 1);
    assert_eq!(
        matrix_vector_product(&rectangular, &particular),
        consistent_rhs
    );
    assert_eq!(
        nullspace_basis,
        vec![[1, 0, 0].map(Fr::from), [0, -2, 1].map(Fr::from)]
    );
    for direction in &nullspace_basis {
        assert_eq!(
            matrix_vector_product(&rectangular, direction),
            [Fr::ZERO; 2]
        );
    }
    println!(
        "2×3 矩阵的秩 = {rank}，零空间维数 = {}",
        nullspace_basis.len()
    );

    // 易错点。启用反例后执行 cargo check --example A04_field_matrices，再恢复注释。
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
// 1. 在唯一解的矩阵中交换两行及右端值，确认行的顺序不会改变解。
// 2. 为两个自由变量各选一个系数，把两个基向量的线性组合加到特解上，验证仍满足 Ax = b。
// 3. 给唯一解的方程组增加一行 [2, 4]。先令对应的右端值为 28，再改为 29，检查解的类型。
//
// 接口练习
// 用 map 和 Fr::sum_of_products 计算 rectangular 与 [1, 1, 1] 的乘积，
// 再用 matrix_vector_product 核对。将库调用的第二个数组改成两个元素，观察编译器如何报出长度差异。
