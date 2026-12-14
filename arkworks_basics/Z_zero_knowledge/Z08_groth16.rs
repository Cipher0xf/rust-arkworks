// 第 Z08 课　Groth16 证明与验证
// 运行：cargo run --example Z08_groth16
// 前置：第 A11 课的双线性配对、第 Z07 课的平方电路。
// 目标：为固定电路生成一套参数，用私有见证生成证明，再只用公开信息验证。
// 先想：电路不变，把 y 从 9 改成 16，哪些材料可以继续用？
//
// 预期输出（不含 Cargo 提示）
// 平方电路的公开输入数量：1
// y = 9，验证原证明：true
// y = 10，验证原证明：false
// 漏传 y：公开输入数量与验证密钥不匹配
// y = 16，验证原证明：false
// 复用参数，y = 16，验证新证明：true

#[path = "../shared/square_circuit.rs"]
mod square_circuit;

use ark_bls12_381::{Bls12_381, Fr};
use ark_groth16::{Groth16, prepare_verifying_key};
use ark_relations::r1cs::SynthesisError;
use rand::rngs::OsRng;
use square_circuit::SquareCircuit;

type Groth16Bls = Groth16<Bls12_381>;

fn main() -> Result<(), SynthesisError> {
    let mut rng = OsRng;

    // 1. 参数生成。沿用 Z07 的空赋值电路。本课在单机模拟可信设置，仅供教学。
    // pk 是证明密钥，其中包含验证密钥 vk。验证者可预计算配对相关的固定部分。
    let pk =
        Groth16Bls::generate_random_parameters_with_reduction(SquareCircuit::default(), &mut rng)?;
    let pvk = prepare_verifying_key(&pk.vk);
    // 验证密钥为常数 1 和每个公开输入各保留一个点。验证者只需传入 [y]。
    let public_inputs = pk.vk.gamma_abc_g1.len() - 1;
    assert_eq!(public_inputs, 1);
    println!("平方电路的公开输入数量：{public_inputs}");

    // 2. 证明者填入 Z07 已检查的赋值。每次生成证明都会从 rng 取新的随机数。
    let y = Fr::from(9);
    let circuit = SquareCircuit::new(y, Fr::from(3));
    let proof = Groth16Bls::create_random_proof_with_reduction(circuit, &pk, &mut rng)?;

    // 3. 验证端只用预处理的验证密钥、证明和公开输入。等式检查在配对库内完成。
    let accepted = Groth16Bls::verify_proof(&pvk, &proof, &[y])?;
    assert!(accepted);
    println!("y = {y}，验证原证明：{accepted}");

    // 4. 保留证明，只改公开输入。拒绝这份证明不能说明 10 在 Fr 中有没有平方根。
    let changed = Fr::from(10);
    let accepted = Groth16Bls::verify_proof(&pvk, &proof, &[changed])?;
    assert!(!accepted);
    println!("y = {changed}，验证原证明：{accepted}");

    // 输入长度不符时，库在准备公开输入的阶段就返回 Err，尚未执行配对等式检查。
    let missing = Groth16Bls::verify_proof(&pvk, &proof, &[]);
    assert_eq!(missing, Err(SynthesisError::MalformedVerifyingKey));
    println!("漏传 y：公开输入数量与验证密钥不匹配");

    // 5. 已知 4² = 16。即使新的陈述为真，原证明也无法通过验证。
    let new_y = Fr::from(16);
    let accepted = Groth16Bls::verify_proof(&pvk, &proof, &[new_y])?;
    assert!(!accepted);
    println!("y = {new_y}，验证原证明：{accepted}");

    // 电路结构不变，可以复用同一套参数为新赋值生成证明。
    let new_circuit = SquareCircuit::new(new_y, Fr::from(4));
    let new_proof = Groth16Bls::create_random_proof_with_reduction(new_circuit, &pk, &mut rng)?;
    let accepted = Groth16Bls::verify_proof(&pvk, &new_proof, &[new_y])?;
    assert!(accepted);
    println!("复用参数，y = {new_y}，验证新证明：{accepted}");
    Ok(())
}

// 练习
// 1. 改用 −3 为 y = 9 生成证明。验证接口的哪些参数需要改变？
// 2. 重新生成一套参数，仍用 y = 9 和原证明，只换验证密钥。预测并检查结果。
//
// 接口练习
// 调用 Groth16Bls::prepare_inputs(&pvk, &[y])，把结果传给 verify_proof_with_prepared_inputs。
// 再用空切片调用 prepare_inputs，确认本课的长度错误在哪一步产生。
