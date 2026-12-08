// 第 A02 课　素性检验、欧拉函数与原根
// 在仓库根目录运行 cargo run --example A02_primes_and_primitive_roots
// 前置知识是第 A01 课的同余、互素和平方乘模幂。
// 学习目标是用试除严格判素，读懂 Miller–Rabin 的一轮检查，并由原根构造指定阶的单位根。
//
// 预期输出（不含 Cargo 提示）
// 561 的素因子及指数 [(3, 1), (11, 1), (17, 1)]，φ(561) = 320
// 561 通过底数 2 的 Fermat 检查，Miller–Rabin 判定它是合数
// 2047 通过底数 2 的 Miller–Rabin 检查，试除判定它是合数
// 模 7：2 的阶为 3，3 的阶为 6，因此 3 是原根
// 模 17：由原根 3 得到四阶单位根 13

mod integer_modular;

use integer_modular::modular_pow;

fn main() {
    // 1. 试除能给出小整数的确切判定与分解。φ(n) 统计 1 到 n 中与 n 互素的数。
    let candidate = 561;
    let factors = prime_factorization(candidate);
    let phi = euler_phi(candidate);
    assert_eq!(factors, [(3, 1), (11, 1), (17, 1)]);
    assert_eq!(phi, 320);
    assert!(is_prime_by_trial_division(17));
    assert!(!is_prime_by_trial_division(candidate));
    assert!(!is_prime_by_trial_division(1));
    assert_eq!(euler_phi(1), 1);
    println!("{candidate} 的素因子及指数 {factors:?}，φ({candidate}) = {phi}");

    // 2. Fermat 小定理给出素数必须满足的条件。561 = 3 × 11 × 17 也能通过底数 2。
    // Miller–Rabin 进一步检查平方链。560 = 2⁴ × 35，这一轮从 2³⁵ mod 561 开始，
    // 得到 263、166、67、1。首项并非 1，平方链也没出现 −1，所以 2 是合数证人。
    assert_eq!(modular_pow(2, candidate - 1, candidate), Some(1));
    assert!(!passes_miller_rabin_round(candidate, 2));
    println!("{candidate} 通过底数 2 的 Fermat 检查，Miller–Rabin 判定它是合数");

    // 通过一轮只表示该底数没有找到合数证据。2047 = 23 × 89 同样能通过底数 2。
    assert!(passes_miller_rabin_round(17, 2));
    assert!(passes_miller_rabin_round(2047, 2));
    assert!(!is_prime_by_trial_division(2047));
    println!("2047 通过底数 2 的 Miller–Rabin 检查，试除判定它是合数");

    // 3. 阶是使 a^k ≡ 1 (mod p) 的最小正整数 k。阶等于 p − 1 的元素称为原根。
    let order_of_two = multiplicative_order(2, 7);
    let order_of_three = multiplicative_order(3, 7);
    assert_eq!(order_of_two, Some(3));
    assert_eq!(order_of_three, Some(6));
    assert_eq!(multiplicative_order(0, 7), None);
    println!("模 7：2 的阶为 3，3 的阶为 6，因此 3 是原根");

    // 4. 若 g 的阶为 p − 1，并且 n 整除 p − 1，则 ω = g^((p − 1) / n) 恰有阶 n。
    // 教学实现。`ark_ff::FftField::get_root_of_unity(n)` 可取已配置的有限域支持的 n 阶单位根。
    let prime = 17;
    let generator = 3;
    let target_order = 4;
    assert_eq!(multiplicative_order(generator, prime), Some(prime - 1));
    assert_eq!((prime - 1) % target_order, 0);
    let omega = modular_pow(generator, (prime - 1) / target_order, prime).expect("模数 17 为正");
    assert_eq!(omega, 13);
    assert_eq!(multiplicative_order(omega, prime), Some(target_order));
    assert_eq!(modular_pow(omega, 2, prime), Some(prime - 1));
    println!("模 {prime}：由原根 {generator} 得到四阶单位根 {omega}");
}

// 教学实现。库接口 `num_prime::nt_funcs::factorize64` 可把 u64 分解为素因子和指数的映射。
fn prime_factorization(mut value: u64) -> Vec<(u64, u32)> {
    assert!(value > 0, "试除分解要求正整数");
    let mut factors = Vec::new();
    let mut divisor = 2;

    // 若剩下的数仍是合数，至少一个因子不超过它的平方根。
    // 用除法比较，省去可能溢出的 divisor × divisor。
    while divisor <= value / divisor {
        let mut exponent = 0;
        while value % divisor == 0 {
            value /= divisor;
            exponent += 1;
        }
        if exponent > 0 {
            factors.push((divisor, exponent));
        }
        divisor += 1;
    }
    if value > 1 {
        factors.push((value, 1));
    }
    factors
}

// 教学实现。库接口 `num_prime::nt_funcs::is_prime64` 给出 u64 的确定性素性判定。
fn is_prime_by_trial_division(value: u64) -> bool {
    value >= 2 && prime_factorization(value) == [(value, 1)]
}

fn euler_phi(value: u64) -> u64 {
    // 教学实现。也可用 factorize64 取得素因子，再按 φ(n) = n·∏(1 − 1/p) 计算。
    // 每个不同的素因子 p 处理一次。
    let mut phi = value;
    for (prime_factor, _) in prime_factorization(value) {
        phi -= phi / prime_factor;
    }
    phi
}

// 教学实现。这里只检查一个底数，is_prime64 则用确定性的 Miller–Rabin 检查完成判定。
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
    let mut squaring_steps = 0;
    while odd_part % 2 == 0 {
        odd_part /= 2;
        squaring_steps += 1;
    }

    let mut power = modular_pow(base, odd_part, candidate).expect("候选数为奇数且至少为 5");
    if power == 1 || power == candidate - 1 {
        return true;
    }
    for _ in 1..squaring_steps {
        power = modular_pow(power, 2, candidate).expect("候选数为奇数且至少为 5");
        if power == candidate - 1 {
            return true;
        }
    }
    false
}

// 这里计算给定元素的阶，可逐个测试候选值是否为原根。
// `ark_ff::FftField::GENERATOR` 是具体有限域预先配置的乘法群生成元。
fn multiplicative_order(element: u64, prime: u64) -> Option<u64> {
    if !is_prime_by_trial_division(prime) || element % prime == 0 {
        return None;
    }

    // 从 p − 1 开始。对每个不同的素因子 q，若 a^(order/q) 仍等于 1，就把阶的候选值除以 q。
    let mut order = prime - 1;
    for (factor, _) in prime_factorization(order) {
        while order % factor == 0 && modular_pow(element, order / factor, prime) == Some(1) {
            order /= factor;
        }
    }
    Some(order)
}

// 练习（先手算，再修改断言，最后运行核对）
// 1. 分解 36，手算 φ(36)，检查多次出现的素因子在欧拉函数公式里用了几次。
// 2. 把 2047 的 Miller–Rabin 底数换成 3，观察换底后能否找到合数证据。
// 3. 用模 17 的原根 3 导出八阶单位根，核对它的第 4 次幂和第 8 次幂。
//
// 第 A03 课会用素数模数和逆元理解有限域运算。第 A07 课会把单位根的各次幂排成 FFT 的求值域。
