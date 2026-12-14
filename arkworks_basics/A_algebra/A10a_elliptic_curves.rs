// 第 A10a 课　椭圆曲线群
// 运行：cargo run --example A10a_elliptic_curves
// 前置：第 A03 课的有限域运算。
// 目标：区分坐标域 Fq 和标量域 Fr，验证 G1 中的点加法和标量乘法。
// 先想：点与它的负元相加后，还能读到仿射坐标吗？
//
// 预期输出（不含 Cargo 提示）
// G1 生成元满足 y² = x³ + 4：true
// 射影与仿射转换往返后仍是同一个点：true
// G + G = [2]G：true
// G + (−G) = O，且 O 的 xy() 返回 None：true

use ark_bls12_381::{Fq, Fr, G1Affine, G1Projective};
use ark_ec::{AffineRepr, CurveGroup, PrimeGroup};
use ark_ff::{AdditiveGroup, Field};

fn main() {
    // 1. G1 是 BLS12-381 在 Fq 上的椭圆曲线群的素数阶子群，G 是库提供的生成元。
    // 仿射形式便于读取坐标。连续做点加法时，射影形式可以把求逆推迟到转回仿射形式。
    let generator = G1Projective::generator();
    let affine: G1Affine = generator.into_affine();
    let (x, y) = affine.xy().expect("生成元有仿射坐标");

    // 库对照。直接代入 Fq 上的曲线方程，再用 is_on_curve 核对。
    // 确认点在曲线上后，再调用 is_in_correct_subgroup_assuming_on_curve 检查它是否属于 G1。
    let curve_constant = Fq::from(4_u64);
    let on_curve = y.square() == x.square() * x + curve_constant;
    assert!(on_curve);
    assert_eq!(affine.is_on_curve(), on_curve);
    assert!(affine.is_in_correct_subgroup_assuming_on_curve());
    println!("G1 生成元满足 y² = x³ + 4：{on_curve}");

    // new_unchecked 直接保存已知坐标 (0, 2)，让我们单独观察曲线方程检查和子群检查。
    let point_on_curve = G1Affine::new_unchecked(Fq::ZERO, Fq::from(2_u64));
    assert!(point_on_curve.is_on_curve());
    assert!(!point_on_curve.is_in_correct_subgroup_assuming_on_curve());

    let same_point = affine.into_group() == generator;
    assert!(same_point);
    println!("射影与仿射转换往返后仍是同一个点：{same_point}");

    // 2. 标量来自 Fr，其模数是 G1 的阶。代码中的 G * a 表示数学记号 [a]G。
    // 这里用点加法和标量乘法相互核对。只需倍点时，可直接调用 generator.double()。
    let two = Fr::from(2_u64);
    let by_addition = generator + generator;
    let by_scalar = generator * two;
    let doubling_matches_scalar_mul = by_addition == by_scalar;
    assert!(doubling_matches_scalar_mul);
    assert_eq!(generator.double(), by_addition);
    println!("G + G = [2]G：{doubling_matches_scalar_mul}");

    // 3. 无穷远点 O 是群加法的单位元。G1Affine 单独记录 O，此时 xy() 返回 None。
    let identity = G1Projective::ZERO;
    assert_eq!(generator + identity, generator);
    let sum_with_inverse = generator + (-generator);
    let is_identity = sum_with_inverse == identity && sum_with_inverse.into_affine().xy().is_none();
    assert!(is_identity);
    println!("G + (−G) = O，且 O 的 xy() 返回 None：{is_identity}");

    // 给曲线点做标量乘法时，右侧需要 Fr。把它换成 Fq 会编译失败。
    // 可取消下一行的注释，用 cargo check --example A10a_elliptic_curves 观察诊断，再恢复。
    // let wrong_scalar = generator * Fq::from(2_u64);
}

// 练习（先预测，再修改断言，最后运行核对）
// 1. 验证 G + G + G 与 [3]G 相等。
// 2. 将 [0]G 转成仿射点，检查 xy() 的返回值，说明为什么无穷远点没有有限仿射坐标。
// 3. 将 [2]G 转成仿射点，取出坐标并检查曲线方程。
//
// 接口练习
// 用 G1Affine::new_unchecked 构造 (0, 0)，调用 is_on_curve 检查。
// 再对 [3]G 的仿射点按顺序调用 is_on_curve 和 is_in_correct_subgroup_assuming_on_curve，比较结果。
//
// 第 A10b 课会给多个曲线点分别乘以对应标量，再把这些结果相加。
