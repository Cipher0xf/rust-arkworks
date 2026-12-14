//! 第 A04b 课和第 A08b 课共用的有限域线性方程组求解。
//! 用 ark-ff 0.5 进行域运算，手写主元选择和行变换，逐步构造解集。

use ark_ff::Field;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum LinearSolution<F, const COLS: usize> {
    Unique([F; COLS]),
    Multiple {
        particular: [F; COLS],
        nullspace_basis: Vec<[F; COLS]>,
    },
    None,
}

/// 对增广矩阵 `[A | b]` 做高斯–约当消元，每次行变换同时更新系数和右端项。
/// 返回系数矩阵 `A` 的秩及解。秩等于主元的个数，无解时也返回这个秩。
/// 若有多个解，所有解都是特解加上零空间基向量的线性组合。
pub(crate) fn solve<F: Field, const ROWS: usize, const COLS: usize>(
    mut matrix: [[F; COLS]; ROWS],
    mut rhs: [F; ROWS],
) -> (usize, LinearSolution<F, COLS>) {
    let mut rank = 0;
    // pivot_rows[column] 记录本列的主元所在行，None 表示自由列。
    let mut pivot_rows = [None; COLS];
    for (column, pivot_for_column) in pivot_rows.iter_mut().enumerate() {
        // 前 rank 行已有主元，只在余下的行中找本列的非零主元。
        let Some(pivot_row) = (rank..ROWS).find(|&row| matrix[row][column] != F::ZERO) else {
            continue;
        };
        matrix.swap(rank, pivot_row);
        rhs.swap(rank, pivot_row);

        // 给整行乘主元的逆，使主元变为 1。
        let inverse = matrix[rank][column].inverse().expect("主元应为非零");
        for entry in &mut matrix[rank] {
            *entry *= inverse;
        }
        rhs[rank] *= inverse;

        // 复制主元行，把这一列在其余各行中的系数消为 0。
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
        *pivot_for_column = Some(rank);
        rank += 1;
    }

    // 前 rank 行有主元，余下各行的系数全为 0。若其中一行右端非零，方程组就有矛盾。
    if rhs[rank..].iter().any(|&entry| entry != F::ZERO) {
        return (rank, LinearSolution::None);
    }

    // 令所有自由变量为 0。主元变量的值就是对应主元行的右端值。
    let particular = pivot_rows.map(|pivot_row| match pivot_row {
        Some(row) => rhs[row],
        None => F::ZERO,
    });
    if rank == COLS {
        return (rank, LinearSolution::Unique(particular));
    }

    // 每次在齐次方程组 Ax = 0 中把一个自由变量设为 1，其余设为 0。
    // 主元变量取该行在自由列上的系数的相反数，使整行的点积为 0。
    let mut nullspace_basis = Vec::with_capacity(COLS - rank);
    for (free_column, pivot_row) in pivot_rows.iter().enumerate() {
        if pivot_row.is_some() {
            continue;
        }
        let mut basis_vector = [F::ZERO; COLS];
        basis_vector[free_column] = F::ONE;
        for (column, &pivot_row) in pivot_rows.iter().enumerate() {
            if let Some(row) = pivot_row {
                basis_vector[column] = -matrix[row][free_column];
            }
        }
        nullspace_basis.push(basis_vector);
    }

    (
        rank,
        LinearSolution::Multiple {
            particular,
            nullspace_basis,
        },
    )
}
