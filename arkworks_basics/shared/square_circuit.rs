//! Z07 用域变量表达平方关系，Z08 把同一电路交给 Groth16。

use ark_bls12_381::Fr;
use ark_r1cs_std::{
    alloc::AllocVar,
    fields::{FieldVar, fp::FpVar},
};
use ark_relations::r1cs::{ConstraintSynthesizer, ConstraintSystemRef, SynthesisError};

// default() 留空两项赋值，供参数生成使用。new(y, x) 填入一次证明所需的值。
#[derive(Default)]
pub(crate) struct SquareCircuit {
    public_y: Option<Fr>,
    witness_x: Option<Fr>,
}

impl SquareCircuit {
    pub(crate) fn new(public_y: Fr, witness_x: Fr) -> Self {
        Self {
            public_y: Some(public_y),
            witness_x: Some(witness_x),
        }
    }
}

impl ConstraintSynthesizer<Fr> for SquareCircuit {
    fn generate_constraints(self, cs: ConstraintSystemRef<Fr>) -> Result<(), SynthesisError> {
        // 两次分配共享同一套约束。Setup 模式跳过取值闭包，依然分配变量并写入约束。
        let y = FpVar::new_input(cs.clone(), || {
            self.public_y.ok_or(SynthesisError::AssignmentMissing)
        })?;
        let x = FpVar::new_witness(cs, || {
            self.witness_x.ok_or(SynthesisError::AssignmentMissing)
        })?;

        // 直接要求 x · x = y。这里返回 Ok(()) 表示成功写入约束，满足性要另行检查。
        x.square_equals(&y)
    }
}
