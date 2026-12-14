//! Z06 手写的平方约束。Z07 用它对照组件生成的电路。

use ark_bls12_381::Fr;
use ark_relations::{
    lc, ns,
    r1cs::{ConstraintLayer, ConstraintSystem, ConstraintSystemRef, SynthesisError, TracingMode},
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

pub(crate) fn square_constraint(
    public_y: Fr,
    witness_x: Fr,
) -> Result<ConstraintSystemRef<Fr>, SynthesisError> {
    let cs = ConstraintSystem::new_ref();
    // y 和 x 是变量编号。闭包提供本次检查用的值，系数不随这些值变化。
    let y = cs.new_input_variable(|| Ok(public_y))?;
    let x = cs.new_witness_variable(|| Ok(witness_x))?;

    // 每个 lc!() 从零线性组合开始。三个参数依次是左因子、右因子和乘积。
    let _scope = ns!(cs, "square");
    cs.enforce_constraint(lc!() + x, lc!() + x, lc!() + y)?;
    Ok(cs)
}

// 仅供调试。保留返回的守卫，检查失败时就能按上面的名字定位约束。
pub(crate) fn trace_constraints() -> impl Drop {
    tracing_subscriber::registry()
        .with(ConstraintLayer::new(TracingMode::OnlyConstraints))
        .set_default()
}
