// 第 Z06 课　R1CS 约束
// 运行：cargo run --example Z06_r1cs_constraints
// 前置：第 A04a 课的矩阵与向量乘法、第 Z00 课的公开输入与私有见证。
// 目标：把 x² = y 写成一条秩一约束，核对手算的系数、库导出的矩阵和检查结果。
// 先想：若赋值向量依次放 1、y、x，要用哪一行系数取出 x？
//
// 预期输出（不含 Cargo 提示）
// 赋值 z = [1, y, x]，A = B = [0, 0, 1]，C = [0, 1, 0]
// y = 9，x = 3，约束满足：true
// y = 9，x = -3，约束满足：true
// y = 9，x = 4，约束满足：false
// 未满足的约束：square

#[path = "../shared/square_constraint.rs"]
mod square_constraint;

use ark_bls12_381::Fr;
use ark_ff::{AdditiveGroup, Field};
use ark_relations::r1cs::SynthesisError;
use square_constraint::{square_constraint, trace_constraints};

// R1CS 的每一行 i 都要求 (Aᵢ · z) × (Bᵢ · z) = Cᵢ · z。
// 本课只有一行。sum_of_products 计算两个等长向量的点积。
fn check_row(y: Fr, x: Fr) -> bool {
    let z = [Fr::ONE, y, x];
    let a = [Fr::ZERO, Fr::ZERO, Fr::ONE];
    let b = a;
    let c = [Fr::ZERO, Fr::ONE, Fr::ZERO];
    Fr::sum_of_products(&a, &z) * Fr::sum_of_products(&b, &z) == Fr::sum_of_products(&c, &z)
}

fn main() -> Result<(), SynthesisError> {
    let _trace = trace_constraints();
    let y = Fr::from(9);
    println!("赋值 z = [1, y, x]，A = B = [0, 0, 1]，C = [0, 1, 0]");

    for (candidate, expected) in [(3, true), (-3, true), (4, false)] {
        // 1. 先按行计算。把 x 从 3 换成 4，乘积从 9 变成 16，右边仍是 9。
        let x = Fr::from(candidate);
        let by_hand = check_row(y, x);
        assert_eq!(by_hand, expected);

        // 2. 打开 shared/square_constraint.rs，读三个线性组合如何传给 enforce_constraint。
        // finalize 整理线性组合。稀疏矩阵每行只存非零项 (系数, 从 0 起的列号)。
        let cs = square_constraint(y, x)?;
        cs.finalize();
        let matrices = cs.to_matrices().expect("默认模式会构造矩阵");
        assert_eq!(matrices.num_constraints, 1);
        assert_eq!(matrices.a, vec![vec![(Fr::ONE, 2)]]);
        assert_eq!(matrices.b, matrices.a);
        assert_eq!(matrices.c, vec![vec![(Fr::ONE, 1)]]);

        // 3. 约束可以成功写入，但当前赋值可能不满足它。失败只排除这一组赋值。
        let satisfied = cs.is_satisfied()?;
        assert_eq!(satisfied, by_hand);
        println!("y = {y}，x = {candidate}，约束满足：{satisfied}");
        if !satisfied {
            let trace = cs.which_is_unsatisfied()?.expect("应能定位失败的约束");
            assert!(trace.lines().any(|line| line.ends_with("::square")));
            println!("未满足的约束：square");
        }
    }
    Ok(())
}

// 练习
// 1. 换成 y = 16，先预测 3、−3 和 4 的检查结果，再修改断言。
// 2. 若关系改成 (x + 1) · x = y，A 的哪一列要改？用 x = 3、y = 12 核对。
//
// 接口练习
// 在第 2 题中用 lc!() + x + Variable::One 表达 x + 1，导入 ark_relations::r1cs::Variable。
// 同步修改 check_row 和矩阵断言，观察一行里出现两个非零项时的列号。
