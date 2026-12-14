//! Z04 与 Z05 共用的 Schnorr 运算。两课只改变挑战 c 的来源。
//! 固定在 BLS12-381 的 G1 上，点用大写字母表示，标量属于 Fr。

use ark_bls12_381::{Fr, G1Projective};
use ark_ec::PrimeGroup;
use ark_ff::{UniformRand, Zero};
use rand::rngs::OsRng;

// 本组示例选用非零见证和非零临时标量，排除 Y 或 R 为单位元的情况。
pub(crate) fn random_nonzero_scalar() -> Fr {
    loop {
        let scalar = Fr::rand(&mut OsRng);
        if !scalar.is_zero() {
            return scalar;
        }
    }
}

// 证明者保留随机数 k，只把 R = kG 交给验证者。
// 不实现 Copy 或 Clone。respond 取得所有权，避免意外用同一个 k 回答两次挑战。
pub(crate) struct ProverRound {
    nonce: Fr,
}

impl ProverRound {
    pub(crate) fn start() -> Self {
        Self {
            nonce: random_nonzero_scalar(),
        }
    }

    pub(crate) fn commitment(&self) -> G1Projective {
        G1Projective::generator() * self.nonce
    }

    pub(crate) fn respond(self, witness: Fr, challenge: Fr) -> Fr {
        self.nonce + challenge * witness
    }
}

// 只接收公开量。已知 Y = xG、R = kG 时，sG = (k + cx)G = R + cY。
// 调用者使用库在 G1 中构造的点。若从字节读取，还须在入口检查编码和子群。
pub(crate) fn verify_response(
    public: G1Projective,
    commitment: G1Projective,
    challenge: Fr,
    response: Fr,
) -> bool {
    if public.is_zero() || commitment.is_zero() {
        return false;
    }
    G1Projective::generator() * response == commitment + public * challenge
}
