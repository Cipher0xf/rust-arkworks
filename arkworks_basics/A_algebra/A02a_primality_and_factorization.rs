// 第 A02a 课　素性检验与因数分解
// 运行：cargo run --example A02a_primality_and_factorization
// 前置：第 A01 课的同余、互素和用平方–乘法计算模幂。
// 目标：用试除给出素因子分解和确切的素性判定，并读懂一轮 Miller–Rabin 检查的结果。
// 先想：2047 通过一轮 Miller–Rabin 检查，能据此断定它是素数吗？
//
// 预期输出（不含 Cargo 提示）
// 561 的素因子及指数 [(3, 1), (11, 1), (17, 1)]
// 561 通过底数 2 的费马检验，Miller–Rabin 判定它是合数
// 2047 通过底数 2 的 Miller–Rabin 检查，试除判定它是合数

#[path = "../shared/factorization.rs"]
mod factorization;
#[path = "../shared/modular.rs"]
mod modular;

use std::collections::BTreeMap;

use factorization::{is_prime_by_trial_division, prime_factorization};
use modular::modular_pow;
use num_prime::nt_funcs::{factorize64, is_prime64};

fn main() {
    // 1. 用试除分解较小的整数，再根据分解结果判定素性。
    let candidate = 561;
    let factors = prime_factorization(candidate);
    assert_eq!(factors, [(3, 1), (11, 1), (17, 1)]);
    assert!(is_prime_by_trial_division(17));
    assert!(!is_prime_by_trial_division(candidate));
    assert!(!is_prime_by_trial_division(1));

    // 库对照。factorize64 返回 BTreeMap<u64, usize>，将试除结果转换成同一类型再比较。
    let trial_factor_map: BTreeMap<_, _> = factors
        .iter()
        .map(|&(prime, exponent)| (prime, exponent as usize))
        .collect();
    assert_eq!(factorize64(candidate), trial_factor_map);
    println!("{candidate} 的素因子及指数 {factors:?}");

    // 2. 由费马小定理，若 p 是素数且 1 ≤ a < p，则 a^(p−1) ≡ 1 (mod p)。
    // 这个条件对某些合数也成立。例如 561 = 3 × 11 × 17 通过了底数 2 的检查。
    // 在素数模下，平方等于 1 的元素只有 ±1，Miller–Rabin 利用这一点检查平方链。
    // 560 = 2⁴ × 35，这一轮从 2³⁵ mod 561 开始，
    // 得到 263、166、67、1。首项不等于 1，链中也没有 −1 的代表元 560，所以 2 证明 561 是合数。
    assert_eq!(modular_pow(2, candidate - 1, candidate), Some(1));
    assert!(!passes_miller_rabin_round(candidate, 2));
    println!("{candidate} 通过底数 2 的费马检验，Miller–Rabin 判定它是合数");

    // 3. 通过一轮表示该底数未能证明它是合数。例如 2047 = 23 × 89 能通过底数 2 的这一轮。
    assert!(passes_miller_rabin_round(17, 2));
    assert!(passes_miller_rabin_round(2047, 2));
    assert!(!is_prime_by_trial_division(2047));

    // 库对照。is_prime64 给出 u64 的确定性素性判定，包括通过底数 2 的合数 2047。
    for value in [1, 17, candidate, 2047] {
        assert_eq!(is_prime64(value), is_prime_by_trial_division(value));
    }
    println!("2047 通过底数 2 的 Miller–Rabin 检查，试除判定它是合数");
}

// 教学实现。这里只检查一个底数。`num_prime::nt_funcs::is_prime64` 提供 u64 的确定性判定。
fn passes_miller_rabin_round(candidate: u64, base: u64) -> bool {
    if candidate <= 3 {
        return candidate >= 2;
    }
    if candidate % 2 == 0 {
        return false;
    }
    assert!(
        (2..=candidate - 2).contains(&base),
        "底数应在 2 到 n − 2 之间"
    );

    // 把 candidate − 1 写成 2^s·d，其中 d 是奇数。
    let mut odd_part = candidate - 1;
    let mut two_exponent = 0;
    while odd_part % 2 == 0 {
        odd_part /= 2;
        two_exponent += 1;
    }

    // 首项可以是 1 或 −1。其余 s − 1 次平方中，出现 −1 也通过这一轮。
    let mut power = modular_pow(base, odd_part, candidate).expect("候选数为奇数且至少为 5");
    if power == 1 || power == candidate - 1 {
        return true;
    }
    for _ in 1..two_exponent {
        power = modular_pow(power, 2, candidate).expect("候选数为奇数且至少为 5");
        if power == candidate - 1 {
            return true;
        }
    }
    false
}

// 练习（先手算，再修改断言，最后运行核对）
// 1. 试除分解 36，核对 2 和 3 各出现几次。再分解 1，理解为什么结果为空。
// 2. 把 2047 的 Miller–Rabin 底数换成 3，观察换底后能否找到合数证据。
//
// 接口练习
// 1. 用 factorize64 分解 625，从映射中读取素因子 5 的指数，再用幂还原 625。
// 2. 用 is_prime64 检查 5 与 625，将两个返回值和分解结果核对。
//
// 第 A02b 课会用素因子分解计算欧拉函数，并用 p − 1 的因子检验元素的阶。
