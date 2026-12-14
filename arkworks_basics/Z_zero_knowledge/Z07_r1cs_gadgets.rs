// 第 Z07 课　电路变量与约束组件
// 运行：cargo run --example Z07_r1cs_gadgets
// 前置：第 Z06 课的赋值向量、线性组合与约束检查。
// 目标：用 FpVar 表达平方关系，比较组件与手写约束的系数矩阵和检查结果。
// 先想：还不知道 x 和 y 的值，能先确定电路有几个变量、几条约束吗？
//
// 预期输出（不含 Cargo 提示）
// 实例列 2（含常数 1），见证列 1，约束 1 条
// y = 9，x = 3，手写：true，组件：true
// y = 9，x = -3，手写：true，组件：true
// y = 9，x = 4，手写：false，组件：false
// 参数生成和实际赋值时，组件生成的矩阵都与手写矩阵一致

#[path = "../shared/square_circuit.rs"]
mod square_circuit;
#[path = "../shared/square_constraint.rs"]
mod square_constraint;

use ark_bls12_381::Fr;
use ark_r1cs_std::{R1CSVar, alloc::AllocVar, fields::fp::FpVar};
use ark_relations::r1cs::{ConstraintSynthesizer, ConstraintSystem, SynthesisError, SynthesisMode};
use square_circuit::SquareCircuit;
use square_constraint::{square_constraint, trace_constraints};

fn main() -> Result<(), SynthesisError> {
    let _trace = trace_constraints();

    // 1. 新系统已有常数 1 这一列。固定的域常量可以直接写进系数，不占新列。
    let setup = ConstraintSystem::<Fr>::new_ref();
    setup.set_mode(SynthesisMode::Setup);
    let seven = FpVar::new_constant(setup.clone(), Fr::from(7))?;
    assert!(seven.is_constant());
    assert_eq!(setup.num_instance_variables(), 1);
    assert_eq!(setup.num_witness_variables(), 0);

    // 2. 读 shared/square_circuit.rs 中的 generate_constraints。
    // new_input 分配公开的 y，new_witness 分配私有的 x，square_equals 写入 x · x = y。
    SquareCircuit::default().generate_constraints(setup.clone())?;
    setup.finalize();
    let shape = setup.to_matrices().expect("Setup 模式会构造矩阵");
    assert_eq!(shape.num_instance_variables, 2);
    assert_eq!(shape.num_witness_variables, 1);
    assert_eq!(shape.num_constraints, 1);
    println!(
        "实例列 {}（含常数 1），见证列 {}，约束 {} 条",
        shape.num_instance_variables, shape.num_witness_variables, shape.num_constraints
    );

    // 3. 默认模式要读取赋值。没有提供值和提供了错误的值会发生什么？
    let missing = SquareCircuit::default().generate_constraints(ConstraintSystem::new_ref());
    assert_eq!(missing, Err(SynthesisError::AssignmentMissing));

    let y = Fr::from(9);
    for (candidate, expected) in [(3, true), (-3, true), (4, false)] {
        let x = Fr::from(candidate);
        let manual = square_constraint(y, x)?;
        let gadget = ConstraintSystem::new_ref();
        SquareCircuit::new(y, x).generate_constraints(gadget.clone())?;

        let by_hand = manual.is_satisfied()?;
        let by_gadget = gadget.is_satisfied()?;
        assert_eq!(by_hand, expected);
        assert_eq!(by_gadget, by_hand);
        println!("y = {y}，x = {candidate}，手写：{by_hand}，组件：{by_gadget}");

        // 4. 三个样本的检查结果一致还不够。把每一行的系数和列号也逐一对照。
        for cs in [manual, gadget] {
            cs.finalize();
            assert_eq!(cs.to_matrices().expect("默认模式会构造矩阵"), shape);
        }
    }
    println!("参数生成和实际赋值时，组件生成的矩阵都与手写矩阵一致");
    Ok(())
}

// 练习
// 1. 如果把 y 也分配成见证，约束还能满足吗？验证者还能指定要检查哪个 y 吗？
// 2. 保留 y 为公开输入，改用 y = 16。重新预测三个结果，哪些矩阵断言需要改变？
//
// 接口练习
// 在 square_circuit.rs 中导入 ark_r1cs_std::eq::EqGadget，把 x.square_equals(&y)
// 换成 x.square()?.enforce_equal(&y)。先预测中间变量和约束条数，再观察哪些断言失败。
// 完成后恢复原写法，Z08 会复用这个电路。
