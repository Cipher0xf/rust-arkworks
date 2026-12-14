// 第 A04b 课　线性方程组与高斯–约当消元
// 运行：cargo run --example A04b_linear_systems
// 前置：第 A04a 课的矩阵向量乘法，以及 Rust 的枚举和模式匹配。
// 目标：用高斯–约当消元求解 Ax = b，区分唯一解、多个解和无解，并用特解和零空间描述解集。
// 先想：第二行是第一行的两倍时，右端项怎样决定方程组是否有解？
//
// 预期输出（不含 Cargo 提示）
// 唯一解 x = [4, 5]，Ax = [5, 23]，秩 = 2
// 线性相关的行与相容的右端项，多个解，秩 = 1
// 特解满足 Ax₀ = b，零空间的基向量满足 Av = 0
// 线性相关的行与矛盾的右端项，无解，秩 = 1
// 2×3 矩阵的秩 = 1，零空间维数 = 2

#[path = "../shared/linear_system.rs"]
mod linear_system;

use ark_bls12_381::Fr;
use ark_ff::{AdditiveGroup, Field};
use linear_system::{LinearSolution, solve};

fn main() {
    solve_unique_system();
    compare_dependent_equations();
    check_nullspace_dimension();
}

fn solve_unique_system() {
    // 沿用上节课的 A 和 b。已知的 x 只用来核对消元结果。
    let matrix = [[0, 1], [2, 3]].map(|row| row.map(Fr::from));
    let expected_solution = [4, 5].map(Fr::from);
    let rhs = [5, 23].map(Fr::from);

    // 1. 先手算。第一行给出 x₂ = 5，代入第二行得 2x₁ = 23 − 15 = 8。
    // solve 从第一列开始选主元，先交换两行，再将主元 2 归一化。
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
}

fn compare_dependent_equations() {
    // 2. 第二行系数是第一行的两倍。若右端也成两倍，消元后第二行是 0 = 0。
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

    // 3. 只改变第二个右端值，令消元后的第二行变成 0 = 1。
    let inconsistent_rhs = [3, 7].map(Fr::from);
    let (rank, solution) = solve(dependent, inconsistent_rhs);
    assert_eq!((rank, solution), (1, LinearSolution::None));
    println!("线性相关的行与矛盾的右端项，无解，秩 = {rank}");
}

fn check_nullspace_dimension() {
    // 4. 只有第二列有主元。第一、三列对应两个自由变量，所以零空间维数为 3 − 1 = 2。
    let rectangular = [[0, 1, 2], [0, 2, 4]].map(|row| row.map(Fr::from));
    let consistent_rhs = [3, 6].map(Fr::from);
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
}

// 用第 A04a 课的库接口按行求点积，代回原方程检验解。
fn matrix_vector_product<F: Field, const ROWS: usize, const COLS: usize>(
    matrix: &[[F; COLS]; ROWS],
    vector: &[F; COLS],
) -> [F; ROWS] {
    std::array::from_fn(|row| F::sum_of_products(&matrix[row], vector))
}

// 练习（先手算，再修改断言，最后运行核对）
// 1. 在唯一解的矩阵中交换两行及右端值，确认行的顺序不会改变解。
// 2. 为两个自由变量各选一个系数，把两个基向量的线性组合加到特解上，验证仍满足 Ax = b。
// 3. 给唯一解的方程组增加一行 [2, 4]。先令对应的右端值为 28，再改为 29，检查解的类型。
//
// 接口练习
// 用 solve 求解单位矩阵对应的方程组，将返回的秩和解与手算结果对照。
