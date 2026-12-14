// 第 Z12 课　PLONK 证明与验证
// 运行：cargo run --example Z12_plonk_proof
// 前置：第 Z05 课的挑战派生、第 Z08 课的 Groth16、第 Z10 课的 KZG 与第 Z11 课的门和复制约束。
// 目标：把平方关系写成 PLONK 电路，区分通用参数、电路编译、证明与验证。
// 先想：如果为乘法门的两个输入各分配一个见证，并给它们相同的值，能保证两者始终相等吗？
//
// 预期输出（不含 Cargo 提示）
// 编译平方电路，使用本地生成的 KZG 参数
// 公开输入只有 y = 9
// y = 9，验证原证明：true
// y = 10，验证原证明：false

use dusk_plonk::prelude::{
    BlsScalar, Circuit, Compiler, Composer, Constraint, Error, PublicParameters,
};
use rand::rngs::OsRng;

// dusk-plonk 0.22.1 使用 BLS12-381。BlsScalar 与 arkworks 的 Fr 是不同的 Rust 类型。
#[derive(Default)]
struct SquareCircuit {
    witness_x: BlsScalar,
    public_y: BlsScalar,
}

impl Circuit for SquareCircuit {
    fn circuit(&self, composer: &mut Composer) -> Result<(), Error> {
        // 第 1 行。把同一个见证编号接到 a、b 两个位置，置换约束会检查两处取值一致。
        let x = composer.append_witness(self.witness_x);
        let product = composer.gate_mul(Constraint::new().mult(1).a(x).b(x));

        // 第 2 行。沿用上一行的乘积编号。门等式为 −product + 0 + y = 0。
        // Some(y) 将 y 放入公开输入，常数项 0 在编译时已经确定。
        composer.assert_equal_constant(product, BlsScalar::zero(), Some(self.public_y));
        Ok(())
    }
}

fn main() -> Result<(), Error> {
    let mut rng = OsRng;

    // 1. 单机演示可信设置，32 是为这个小电路预留的容量。实际库还会添加辅助门。
    // 与 Z08 对照，这一步只指定容量。编译时才给出电路类型和交互记录的域分离标签。
    let params = PublicParameters::setup(32, &mut rng)?;
    let label = b"rust-arkworks/Z12/square/v1";
    let (prover, verifier) = Compiler::compile::<SquareCircuit>(&params, label)?;
    println!("编译平方电路，使用本地生成的 KZG 参数");

    // 2. 证明者填入赋值。库在内部承诺导线多项式，用置换累积乘积检查复制关系，
    // 构造商多项式，再对挑战点及其移位点的求值生成 KZG 开启证明。
    let circuit = SquareCircuit {
        witness_x: BlsScalar::from(3),
        public_y: BlsScalar::from(9),
    };
    let (proof, public_inputs) = prover.prove(&mut rng, &circuit)?;

    // 3. 验证者独立确定要验证的公开输入。这里额外核对证明接口返回的值和顺序。
    let expected_y = BlsScalar::from(9);
    assert_eq!(public_inputs, [expected_y]);
    println!("公开输入只有 y = 9");
    verifier.verify(&proof, &[expected_y])?;
    println!("y = 9，验证原证明：true");

    // 4. 仍然传一个公开输入，只改数值。Dusk 用 Err 表示拒绝，Z08 对应的是 Ok(false)。
    let changed = verifier.verify(&proof, &[BlsScalar::from(10)]);
    assert_eq!(changed, Err(Error::ProofVerificationError));
    println!("y = 10，验证原证明：false");
    Ok(())
}

// 练习
// 1. 只改见证为 −3，保留公开输入 9。要不要重新生成通用参数和编译电路？
// 2. 复用 prover 和 verifier，为 x = 4、y = 16 生成新证明，交叉验证新旧证明。
//
// 接口练习
// 先调用 SquareCircuit::default().size() 查看包含辅助门的约束数。
// 再把验证输入换成空切片，比较输入数量错误和本课的 ProofVerificationError。
