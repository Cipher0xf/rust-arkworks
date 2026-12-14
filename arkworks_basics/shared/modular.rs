//! 第 A01、A02a、A02b、C04 课共用的整数模幂。

/// 用平方–乘法计算 `base^exponent mod modulus`。模数为 0 时返回 `None`。
/// 教学实现。任意精度整数可用 `num_bigint::BigUint::modpow`，该接口要求模数非零。
pub(crate) fn modular_pow(base: u64, mut exponent: u64, modulus: u64) -> Option<u64> {
    if modulus == 0 {
        return None;
    }

    // 两个 u64 值的乘积可以完整放进 u128，随后取模，避免乘法先溢出。
    let modulus = u128::from(modulus);
    let mut power = u128::from(base) % modulus;
    let mut result = 1 % modulus;
    while exponent != 0 {
        // 从最低位开始读取指数。位为 1 时，把当前的 base^(2^i) 乘进结果。
        if exponent & 1 == 1 {
            result = result * power % modulus;
        }
        power = power * power % modulus;
        exponent >>= 1;
    }
    Some(result as u64)
}
