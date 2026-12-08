// 第 A10a 课　椭圆曲线群
// 在仓库根目录运行 cargo run --quiet --example A10a_elliptic_curves
// 前置知识是第 A03 课的有限域运算。
// 学习目标是区分坐标域 Fq 和标量域 Fr，验证 G1 中的点加法和标量乘法。
//
// 预期输出（不含 Cargo 提示）
// G1 生成元满足 y² = x³ + 4：true
// 射影与仿射转换往返后仍是同一个点：true
// G + G = [2]G：true
// G + (−G) = O，且 O 的仿射坐标为 None：true

use ark_bls12_381::{Fq, Fr, G1Affine, G1Projective};
use ark_ec::{AffineRepr, CurveGroup, PrimeGroup};
use ark_ff::{AdditiveGroup, Field};

fn main() {
    // 1. G1 是 BLS12-381 在 Fq 上的椭圆曲线群的素数阶子群。生成元 G 由库提供。
    // 仿射形式便于读取坐标。射影形式可以在连续做点加法时减少对域元素求逆的次数。
    let generator = G1Projective::generator();
    let affine: G1Affine = generator.into_affine();
    let (x, y) = affine.xy().expect("生成元有仿射坐标");

    // 展开 Fq 上的曲线方程以便手算核对。可直接调用 G1Affine::is_on_curve() 做曲线检查。
    // 已确认点在曲线上时，可用 is_in_correct_subgroup_assuming_on_curve() 检查 G1 子群成员资格。
    let curve_constant = Fq::from(4_u64);
    let on_curve = y.square() == x.square() * x + curve_constant;
    assert!(on_curve);
    println!("G1 生成元满足 y² = x³ + 4：{on_curve}");

    let same_point = affine.into_group() == generator;
    assert!(same_point);
    println!("射影与仿射转换往返后仍是同一个点：{same_point}");

    // 2. 标量来自 Fr，其模数是 G1 的阶。代码中的 G * a 表示数学记号 [a]G。
    // 这里用点加法和标量乘法相互核对。只需倍点时，可直接调用 generator.double()。
    let two = Fr::from(2_u64);
    let by_addition = generator + generator;
    let by_scalar = generator * two;
    let same_double = by_addition == by_scalar;
    assert!(same_double);
    println!("G + G = [2]G：{same_double}");

    // 3. 无穷远点 O 是群加法的单位元。G1Affine 单独记录 O，此时 xy() 返回 None。
    let identity = G1Projective::ZERO;
    assert_eq!(generator + identity, generator);
    let sum_with_inverse = generator + (-generator);
    let is_identity = sum_with_inverse == identity && sum_with_inverse.into_affine().xy().is_none();
    assert!(is_identity);
    println!("G + (−G) = O，且 O 的仿射坐标为 None：{is_identity}");

    // 易错点。给曲线点做标量乘法时，右侧需要 Fr。把它换成 Fq 会编译失败。
    // 可取消下一行的注释，用 cargo check --example A10a_elliptic_curves 观察诊断，再恢复。
    // let wrong_scalar = generator * Fq::from(2_u64);
}

// 练习（先预测，再修改断言，最后运行核对）
// 1. 验证 G + G + G 与 [3]G 相等。
// 2. 检查 [0]G 的 xy() 返回什么，再试着解释它为什么无法代入仿射曲线方程。
// 3. 将 [2]G 转成仿射点，取出坐标并检查曲线方程。
//
// 第 A10b 课会给多个曲线点分别乘以对应标量，再把这些结果相加。
