//! 第 A02a、A02b 课共用的试除分解和素性判定。

/// 按素因子从小到大返回 (素因子, 指数)。输入为 1 时返回空列表。
/// 教学实现。库接口 `num_prime::nt_funcs::factorize64` 返回素因子到指数的映射。
pub(crate) fn prime_factorization(mut remaining: u64) -> Vec<(u64, u32)> {
    assert!(remaining > 0, "试除分解要求正整数");
    let mut factors = Vec::new();
    let mut divisor = 2;

    // 若剩下的数仍是合数，至少一个因子不超过它的平方根。
    // 用除法比较，省去可能溢出的 divisor × divisor。
    while divisor <= remaining / divisor {
        let mut exponent = 0;
        while remaining % divisor == 0 {
            remaining /= divisor;
            exponent += 1;
        }
        if exponent > 0 {
            factors.push((divisor, exponent));
        }
        divisor += 1;
    }
    // 若退出循环时仍有大于 1 的剩余部分，它本身是素数。
    if remaining > 1 {
        factors.push((remaining, 1));
    }
    factors
}

/// 值至少为 2 且分解结果只有自身的一次幂时，该值为素数。
/// 教学实现。库接口 `num_prime::nt_funcs::is_prime64` 给出 u64 的确定性素性判定。
pub(crate) fn is_prime_by_trial_division(value: u64) -> bool {
    value >= 2 && prime_factorization(value) == [(value, 1)]
}
