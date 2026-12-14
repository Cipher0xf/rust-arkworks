// 第 A01 课　整数模运算与 CRT
// 运行：cargo run --example A01_integer_modular_arithmetic
// 前置：第 A00 课的 Cargo 示例和 Rust 基础课的循环、整数类型与 Option。
// 目标：从 GCD 和 Bézout 等式推导模逆，再用中国剩余定理（CRT）合并两条同余式。
// 先想：模 6 余 2 时，模 8 余 4 和余 3 哪个条件相容？
//
// 预期输出（不含 Cargo 提示）
// gcd(48, 18) = 6，lcm(48, 18) = 144
// lcm(0, 18) = Some(0)，lcm(u64::MAX, 2) = None
// 240 × (-9) + 46 × 47 = 2
// 3^13 mod 17 = 12
// 模 12 的逆元，5 → Some(5)，6 → None
// 模 3 余 2、模 5 余 3，合并为模 15 余 8
// 模 6 余 2、模 8 余 4，合并为模 24 余 20
// 模 6 余 2、模 8 余 3，合并结果 = None

#[path = "../shared/modular.rs"]
mod modular;

use modular::modular_pow;
use num_bigint::BigUint;
use num_integer::Integer;

fn main() {
    compare_gcd_and_lcm();
    verify_bezout_identity();
    compare_modular_powers();
    check_modular_inverses();
    check_crt_examples();
}

fn compare_gcd_and_lcm() {
    // 1. 辗转相除每步把 (a, b) 换成 (b, a % b)，直到 b 为 0。
    let (left, right) = (48_u64, 18_u64);
    let divisor = gcd(left, right);
    let multiple = checked_lcm(left, right).expect("144 可以用 u64 表示");
    assert_eq!((divisor, multiple), (6, 144));
    assert_eq!(gcd(0, 0), 0);
    assert_eq!(gcd(18, 0), 18);

    // 库对照。导入 Integer 后，可以在整数上调用 gcd 和 lcm。
    assert_eq!(left.gcd(&right), divisor);
    assert_eq!(left.lcm(&right), multiple);
    println!("gcd({left}, {right}) = {divisor}，lcm({left}, {right}) = {multiple}");

    let lcm_with_zero = checked_lcm(0, 18);
    let lcm_overflow = checked_lcm(u64::MAX, 2);
    assert_eq!(lcm_with_zero, Some(0));
    assert_eq!(lcm_overflow, None);
    assert_eq!(checked_lcm(u64::MAX, u64::MAX), Some(u64::MAX));
    // u64 的 lcm 需要结果可表示。换成 BigUint 就能保留这个超出 u64 的结果。
    let wide_multiple = BigUint::from(u64::MAX).lcm(&BigUint::from(2_u64));
    assert_eq!(wide_multiple, BigUint::from(u128::from(u64::MAX) * 2));
    assert!(u64::try_from(wide_multiple).is_err());
    println!("lcm(0, 18) = {lcm_with_zero:?}，lcm(u64::MAX, 2) = {lcm_overflow:?}");
}

fn verify_bezout_identity() {
    // 2. 扩展欧几里得算法还求出两个整数系数，使 a·x + b·y = gcd(a, b)。
    let (left, right) = (240_u64, 46_u64);
    let (divisor, x, y) = extended_gcd(left, right);
    assert_eq!(divisor, gcd(left, right));
    let (a, b) = (i128::from(left), i128::from(right));
    assert_eq!(a * x + b * y, i128::from(divisor));

    // 库对照。用有符号类型容纳负系数，再用 Bézout 等式核对库返回的系数。
    let library_gcd = a.extended_gcd(&b);
    assert_eq!(library_gcd.gcd, i128::from(divisor));
    assert_eq!(a * library_gcd.x + b * library_gcd.y, library_gcd.gcd);
    println!("{a} × ({x}) + {b} × {y} = {divisor}");
}

fn compare_modular_powers() {
    // 3. 13 = 8 + 4 + 1。连续平方得到 3 的 1、2、4、8 次幂，再选取指数为 1、4、8 的三项相乘。
    let (base, exponent, modulus) = (3_u64, 13_u64, 17_u64);
    let power = modular_pow(base, exponent, modulus).expect("模数 17 有效");
    assert_eq!(power, 12);
    assert_eq!(modular_pow(u64::MAX - 1, 2, u64::MAX), Some(1));
    assert_eq!(modular_pow(3, 0, 1), Some(0));
    assert_eq!(modular_pow(3, 13, 0), None);

    // 库对照。BigUint::modpow 的指数和模数都是 BigUint 引用，模数为 0 时会 panic。
    let [big_base, big_exponent, big_modulus] = [base, exponent, modulus].map(BigUint::from);
    assert_eq!(
        big_base.modpow(&big_exponent, &big_modulus),
        BigUint::from(power)
    );
    println!("{base}^{exponent} mod {modulus} = {power}");
}

fn check_modular_inverses() {
    // 4. gcd(a, m) = 1 时，Bézout 等式对 m 取模后得到 a·x ≡ 1 (mod m)。
    // 模 12 时，5 与 12 互素，6 与 12 的最大公约数是 6。6·2 ≡ 0 说明 6 是零因子。
    let inverse_five = modular_inverse(5, 12);
    let inverse_six = modular_inverse(6, 12);
    assert_eq!(inverse_five, Some(5));
    assert_eq!(inverse_five.map(|value| 5 * value % 12), Some(1));
    assert_eq!(inverse_six, None);

    // 库对照。模数须为正。modinv 用 Option 表示给定元素是否有逆元。
    let modulus = BigUint::from(12_u64);
    assert_eq!(
        BigUint::from(5_u64).modinv(&modulus),
        inverse_five.map(BigUint::from)
    );
    assert_eq!(
        BigUint::from(6_u64).modinv(&modulus),
        inverse_six.map(BigUint::from)
    );
    println!("模 12 的逆元，5 → {inverse_five:?}，6 → {inverse_six:?}");
}

fn check_crt_examples() {
    // 5. 当两个余数对模数的最大公约数同余时，两个同余式相容，解在模最小公倍数下唯一。
    // 模数互素时，最大公约数为 1，因此任意两个余数都满足相容条件。
    let coprime = merge_congruences((2, 3), (3, 5)).expect("模 3 和模 5 可以合并");
    assert_eq!(coprime, (8, 15));
    assert_eq!((coprime.0 % 3, coprime.0 % 5), (2, 3));
    println!(
        "模 3 余 2、模 5 余 3，合并为模 {} 余 {}",
        coprime.1, coprime.0
    );

    let compatible = merge_congruences((2, 6), (4, 8)).expect("两个余数对 2 同余");
    assert_eq!(compatible, (20, 24));
    assert_eq!((compatible.0 % 6, compatible.0 % 8), (2, 4));
    assert_eq!(merge_congruences((4, 8), (2, 6)), Some(compatible));
    println!(
        "模 6 余 2、模 8 余 4，合并为模 {} 余 {}",
        compatible.1, compatible.0
    );

    let incompatible = merge_congruences((2, 6), (3, 8));
    assert_eq!(incompatible, None);
    assert_eq!(merge_congruences((0, u64::MAX), (0, 2)), None);
    println!("模 6 余 2、模 8 余 3，合并结果 = {incompatible:?}");
}

// 教学实现。库接口 `num_integer::Integer::gcd` 可直接求最大公约数。
fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

// 教学实现。`num_integer::Integer::lcm` 可求最小公倍数。需要用 Option 报告 u64 溢出时，仍需检查乘法。
fn checked_lcm(a: u64, b: u64) -> Option<u64> {
    if a == 0 || b == 0 {
        return Some(0);
    }
    (a / gcd(a, b)).checked_mul(b)
}

// 教学实现。也可在 i128 上调用 `num_integer::Integer::extended_gcd`，得到最大公约数和两个有符号的 Bézout 系数。
fn extended_gcd(a: u64, b: u64) -> (u64, i128, i128) {
    let (mut previous_remainder, mut remainder) = (a, b);
    let (mut previous_x, mut x) = (1_i128, 0_i128);
    let (mut previous_y, mut y) = (0_i128, 1_i128);
    while remainder != 0 {
        let quotient = previous_remainder / remainder;
        (previous_remainder, remainder) = (remainder, previous_remainder % remainder);

        // r_new = r_previous − q·r。余数的两个 Bézout 系数也按这个关系更新。
        let quotient = i128::from(quotient);
        (previous_x, x) = (x, previous_x - quotient * x);
        (previous_y, y) = (y, previous_y - quotient * y);
    }
    (previous_remainder, previous_x, previous_y)
}

// 教学实现。任意精度整数可用 `num_bigint::BigUint::modinv`，该接口要求模数非零。
fn modular_inverse(value: u64, modulus: u64) -> Option<u64> {
    if modulus == 0 {
        return None;
    }
    let (divisor, coefficient, _) = extended_gcd(value, modulus);
    (divisor == 1).then(|| coefficient.rem_euclid(i128::from(modulus)) as u64)
}

// 教学实现。用扩展欧几里得算法合并同余，覆盖模数互素和模数有公因子的相容情况。
// 每条同余式用 (余数, 模数) 表示。返回的代表元在 0 到新模数减 1 之间。
// 模数为 0、同余不相容或最小公倍数超出 u64 时返回 None。
fn merge_congruences((a, m): (u64, u64), (b, n): (u64, u64)) -> Option<(u64, u64)> {
    if m == 0 || n == 0 {
        return None;
    }

    // 写成 x = a + m·t，将第二条同余化为 m·t ≡ b − a (mod n)。
    let (divisor, coefficient, _) = extended_gcd(m, n);
    let difference = i128::from(b) - i128::from(a);
    let common = i128::from(divisor);
    if difference % common != 0 {
        return None;
    }

    // 设 g = gcd(m, n)，Bézout 等式中的 m 的系数为 u。同除以 g 得 (m/g)·u ≡ 1 (mod n/g)。
    // 因此 t ≡ ((b − a)/g)·u (mod n/g)。
    let reduced_n = i128::from(n / divisor);
    let reduced_difference = (difference / common).rem_euclid(reduced_n) as u128;
    let inverse = coefficient.rem_euclid(reduced_n) as u128;
    let multiplier = reduced_difference * inverse % reduced_n as u128;
    let modulus = (m / divisor).checked_mul(n)?;
    let solution = (u128::from(a) + u128::from(m) * multiplier) % u128::from(modulus);
    Some((solution as u64, modulus))
}

// 易错点。负的 Bézout 系数需要用 rem_euclid 变成模数范围内的标准代表元。
// 只用 `%` 可能得到负余数。先在 u64 中计算乘积再取模，也可能在取模前溢出。
//
// 练习（先手算，再运行核对）
// 1. 求 gcd(84, 30) 与对应的 Bézout 系数，代回等式核对。
// 2. 求 12 在模 35 下的逆元，验证两数相乘后模 35 余 1。
// 3. 合并 x ≡ 2 (mod 4) 与 x ≡ 6 (mod 8)，检查所得模数和代表元。
//
// 接口练习
// 1. 在 i128 上调用 extended_gcd 求 99 和 78 的最大公约数，取出 gcd、x 和 y 核对 Bézout 等式。
// 2. 用 BigUint::modinv 分别求 7 和 14 在模 20 下的逆元，用 match 处理两种返回值。
// 3. 用 BigUint::modpow 求 2^100 mod 17，同 modular_pow 的结果对照。加上检查使模数为 0 时跳过库调用。
