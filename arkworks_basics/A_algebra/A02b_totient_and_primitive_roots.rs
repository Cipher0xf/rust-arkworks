// 第 A02b 课　欧拉函数、乘法阶与原根
// 在仓库根目录运行 cargo run --example A02b_totient_and_primitive_roots
// 前置知识是第 A01 课的同余和快速模幂，以及第 A02a 课的素因子分解。
// 学习目标是用素因子分解计算欧拉函数，求模素数的乘法阶，并由原根构造指定阶的单位根。
//
// 预期输出（不含 Cargo 提示）
// φ(561) = 320
// 模 7：2 的阶为 3，3 的阶为 6，因此 3 是原根
// 模 17：由原根 3 得到四阶单位根 13

// 从模块名跳转到 `factorization.rs` 可查看试除分解和素性判定的实现。
mod factorization;
// 从模块名跳转到 `modular.rs`，可查看用平方–乘法求模幂的实现。
mod modular;

use ark_ff::{FftField, Fp64, MontBackend, MontConfig};
use factorization::{is_prime_by_trial_division, prime_factorization};
use modular::modular_pow;
use num_prime::nt_funcs::factorize64;

// 用与整数算例相同的模数和原根配置 ark-ff 的小素域。
#[derive(MontConfig)]
#[modulus = "17"]
#[generator = "3"]
struct F17Config;
type F17 = Fp64<MontBackend<F17Config, 1>>;

fn main() {
    // 1. φ(n) 统计 1 到 n 中与 n 互素的整数个数。沿用 A02a 的 561 = 3 × 11 × 17。
    // 若 a 与 n 互素，欧拉定理给出 a^φ(n) ≡ 1 (mod n)。这里用 a = 2 核对。
    let modulus = 561;
    let phi = euler_totient(modulus);
    assert_eq!(phi, 320);
    assert_eq!(euler_totient(1), 1);
    assert_eq!(modular_pow(2, phi, modulus), Some(1));

    // 库对照。素因数分解交给 factorize64。欧拉函数的乘积公式只用到映射的键。
    let phi_from_library_factors = factorize64(modulus)
        .into_keys()
        .fold(modulus, |count, prime| count - count / prime);
    assert_eq!(phi_from_library_factors, phi);
    println!("φ({modulus}) = {phi}");

    // 2. 对素数 p，φ(p) = p − 1，非零剩余类构成乘法群。
    // 非零元素 a 的乘法阶是满足 a^k ≡ 1 (mod p) 的最小正整数 k。阶为 p − 1 的元素是原根。
    let order_of_two = multiplicative_order(2, 7);
    let order_of_three = multiplicative_order(3, 7);
    assert_eq!(order_of_two, Some(3));
    assert_eq!(order_of_three, Some(6));
    assert_eq!(multiplicative_order(0, 7), None);
    println!("模 7：2 的阶为 3，3 的阶为 6，因此 3 是原根");

    // 3. 若 g 的阶为 p − 1，且正整数 n 整除 p − 1，则 ω = g^((p − 1) / n) 的阶恰为 n。
    // 这样的 ω 称为本原 n 次单位根。
    let prime = 17;
    let generator = 3;
    let target_order = 4;
    assert_eq!(multiplicative_order(generator, prime), Some(prime - 1));
    assert_eq!((prime - 1) % target_order, 0);
    let omega = modular_pow(generator, (prime - 1) / target_order, prime).expect("模数 17 为正");
    assert_eq!(omega, 13);
    assert_eq!(multiplicative_order(omega, prime), Some(target_order));
    assert_eq!(modular_pow(omega, 2, prime), Some(prime - 1));

    // 库对照。FftField 提供已配置的生成元，以及指定阶的本原单位根。
    // F17 的非零元素群有 16 个元素，库无法从中取得阶为 3 的元素。
    assert_eq!(F17::GENERATOR, F17::from(generator));
    assert_eq!(F17::get_root_of_unity(target_order), Some(F17::from(omega)));
    assert_eq!(F17::get_root_of_unity(3), None);
    println!("模 {prime}：由原根 {generator} 得到四阶单位根 {omega}");
}

// 对正整数 n 按 φ(n) = n·∏(1 − 1/p) 计算，每个不同的素因子 p 处理一次。
// 教学实现。素因子也可通过 `num_prime::nt_funcs::factorize64` 取得。
fn euler_totient(value: u64) -> u64 {
    let mut phi = value;
    for (prime_factor, _) in prime_factorization(value) {
        phi -= phi / prime_factor;
    }
    phi
}

// 教学实现。模数非素数或元素模 p 等于 0 时，返回 None。
// 对模素数 p 的非零剩余类 a，若每个素因子 q | p − 1 都满足 a^((p−1)/q) ≠ 1 (mod p)，则 a 是原根。
// `ark_ff::FftField::GENERATOR` 提供具体有限域预先配置的乘法群生成元。
fn multiplicative_order(element: u64, prime: u64) -> Option<u64> {
    if !is_prime_by_trial_division(prime) || element % prime == 0 {
        return None;
    }

    // 真实的阶整除 p − 1。从 p − 1 开始，只要 a^(order/q) ≡ 1 (mod p)，就将候选阶除以 q。
    let mut order = prime - 1;
    for (factor, _) in prime_factorization(order) {
        while order % factor == 0 && modular_pow(element, order / factor, prime) == Some(1) {
            order /= factor;
        }
    }
    Some(order)
}

// 练习（先手算，再修改断言，最后运行核对）
// 1. 分解 36，手算 φ(36)，检查重复出现的素因子各参与几次计算。
// 2. 手算 2 和 3 在模 11 下的乘法阶，判断哪些元素是原根。
// 3. 用模 17 的原根 3 构造八阶单位根，核对它的第 4 次幂和第 8 次幂。
//
// 接口练习
// 1. 用 factorize64 的映射计算 φ(36)，再用 euler_totient 核对。
// 2. 用 F17::get_root_of_unity 请求 8 阶和 32 阶的本原单位根，分别处理 Some 与 None。
//    对成功取出的单位根，用 Field::pow 核对它的第 4 次幂与第 8 次幂。
//
// 第 A07 课沿用模 17 的本原四次单位根 13，以它的各次幂作为 NTT 的求值点。
