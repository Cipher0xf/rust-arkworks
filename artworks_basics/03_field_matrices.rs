// 第 03 课 · 有限域向量与矩阵
// 运行 cargo run --example 03_field_matrices
// 前置知识包括第 02 课的有限域运算和 Rust 基础课的数组、泛型与枚举。
// 学习目标是计算点积和矩阵向量乘积，用行变换求解 Ax = b，并根据秩区分三种解的情况。
//
// 预期输出（不含 Cargo 提示）
// 第一行与 x 的点积 = 5
// 唯一解 x = [4, 5]，Ax = [5, 23]，秩 = 2
// 线性相关的行与相容的右端项，多个解，秩 = 1
// 线性相关的行与矛盾的右端项，无解，秩 = 1

use ark_bls12_381::Fr;
use ark_ff::Field;

fn main() {
    // 一、A 的每一行与向量的点积给出 Ax 的一个分量。
    let matrix = [[0, 1], [2, 3]].map(|row| row.map(Fr::from));
    let expected = [4, 5].map(Fr::from);
    let rhs = [5, 23].map(Fr::from);
    let first_component = dot(&matrix[0], &expected);
    assert_eq!(first_component, rhs[0]);
    println!("第一行与 x 的点积 = {first_component}");

    // 二、第一行的首项是 0。先交换两行，再用非零主元消元。
    // 矩阵和向量由可复制的 Fr 元素组成，解方程时传入副本，便于拿原矩阵代回检查。
    let (rank, solution) = solve(matrix, rhs);
    let LinearSolution::Unique(solution) = solution else {
        panic!("这个方程组应有唯一解");
    };
    assert_eq!(rank, 2);
    assert_eq!(solution, expected);
    let actual_rhs = matrix_vector_product(&matrix, &solution);
    assert_eq!(actual_rhs, rhs);
    println!(
        "唯一解 x = [{}, {}]，Ax = [{}, {}]，秩 = {rank}",
        solution[0], solution[1], actual_rhs[0], actual_rhs[1],
    );

    // 三、第二行系数是第一行的两倍。若右端也成两倍，消元后第二行是 0 = 0。
    // 一个变量可自由选择。例如 [3, 0] 和 [1, 1] 都满足两个方程。
    let dependent = [[1, 2], [2, 4]].map(|row| row.map(Fr::from));
    let consistent_rhs = [3, 6].map(Fr::from);
    let (rank, solution) = solve(dependent, consistent_rhs);
    assert_eq!((rank, solution), (1, LinearSolution::Multiple));
    assert_eq!(
        matrix_vector_product(&dependent, &[3, 0].map(Fr::from)),
        consistent_rhs,
    );
    assert_eq!(
        matrix_vector_product(&dependent, &[1, 1].map(Fr::from)),
        consistent_rhs,
    );
    println!("线性相关的行与相容的右端项，多个解，秩 = {rank}");

    // 四、只改变第二个右端值，令消元后的第二行变成 0 = 1。
    let inconsistent_rhs = [3, 7].map(Fr::from);
    let (rank, solution) = solve(dependent, inconsistent_rhs);
    assert_eq!((rank, solution), (1, LinearSolution::None));
    println!("线性相关的行与矛盾的右端项，无解，秩 = {rank}");

    // 易错点。启用反例后执行 cargo check --example 03_field_matrices，再恢复注释。
    // let _bad = matrix_vector_product(&matrix, &[Fr::from(1)]);
    // 编译失败，因为长度为 1 的向量无法与列数为 2 的矩阵相乘。
}

// const N 是编译时确定的长度，两个数组共享同一个 N。
fn dot<F: Field, const N: usize>(left: &[F; N], right: &[F; N]) -> F {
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
    std::array::from_fn(|row| dot(&matrix[row], vector))
}

#[derive(Debug, PartialEq, Eq)]
enum LinearSolution<F, const COLS: usize> {
    Unique([F; COLS]),
    Multiple,
    None,
}

// 对增广矩阵 [A | b] 做高斯–约当消元。这里单独保存 b，但每次行变换都同时更新两部分。
// 返回 A 的秩和解的类型。有限域中，相容方程组有 |F|^(列数 - 秩) 个解。
fn solve<F: Field, const ROWS: usize, const COLS: usize>(
    mut matrix: [[F; COLS]; ROWS],
    mut rhs: [F; ROWS],
) -> (usize, LinearSolution<F, COLS>) {
    let mut rank = 0;
    for column in 0..COLS {
        // 前 rank 行已有主元。只在余下的行寻找本列的非零主元。
        let Some(pivot_row) = (rank..ROWS).find(|&row| matrix[row][column] != F::ZERO) else {
            continue;
        };
        matrix.swap(rank, pivot_row);
        rhs.swap(rank, pivot_row);

        // 非零域元素可逆。给整行乘主元的逆，使主元变为 1。
        let inverse = matrix[rank][column].inverse().expect("主元应为非零");
        for entry in &mut matrix[rank] {
            *entry *= inverse;
        }
        rhs[rank] *= inverse;

        // 复制主元行，随后把这一列在其余各行中的系数消为 0。
        let pivot = matrix[rank];
        let pivot_rhs = rhs[rank];
        for (row_index, (row, right_value)) in matrix.iter_mut().zip(&mut rhs).enumerate() {
            if row_index == rank {
                continue;
            }
            let factor = row[column];
            for (entry, pivot_entry) in row.iter_mut().zip(pivot) {
                *entry -= factor * pivot_entry;
            }
            *right_value -= factor * pivot_rhs;
        }
        rank += 1;
    }

    // 消元结束后，从第 rank 行起，A 的系数全是 0。右端若有非零元素，就出现矛盾。
    if rhs[rank..].iter().any(|&entry| entry != F::ZERO) {
        return (rank, LinearSolution::None);
    }
    if rank < COLS {
        return (rank, LinearSolution::Multiple);
    }
    // 每列都有主元时，A 的前 COLS 行已经是单位矩阵。对应的右端值就是解。
    (
        rank,
        LinearSolution::Unique(std::array::from_fn(|column| rhs[column])),
    )
}

// 练习。先手算，再修改数据并运行核对。
// 1. 在唯一解的矩阵中交换两行及右端值，确认行的顺序不会改变解。
// 2. 对线性相关的方程组，另外找两组不同的解，用矩阵向量乘法核对。
// 3. 给唯一解的方程组增加一行 [2, 4]。先令对应的右端值为 28，再改为 29，检查解的类型。
