//! A02b、A07a、A07b 用同一个模 17 素域，便于从整数运算过渡到 NTT。
use ark_ff::{Fp64, MontBackend, MontConfig};

// 3 的乘法阶为 16，生成全部非零元素。A02b 用整数模幂核对这个条件。
#[derive(MontConfig)]
#[modulus = "17"]
#[generator = "3"]
pub(crate) struct F17Config;
pub(crate) type F17 = Fp64<MontBackend<F17Config, 1>>;
