// 第 A10b 课　多标量乘法（MSM）
// 运行：cargo run --example A10b_msm
// 前置：第 A10a 课的 G1 群、标量乘法与仿射坐标。
// 目标：把标量和曲线点逐项对应，计算每个点的标量倍数之和。
// 先想：三个点只有两个标量时，msm 会忽略第三个点吗？
//
// 预期输出（不含 Cargo 提示）
// MSM 与逐项标量乘法后相加一致：true
// 手算核对：2G + 3(2G) + 4(3G) = 20G
// 长度不一致：3 个点、2 个标量，返回 Err(2)

use ark_bls12_381::{Fr, G1Projective};
use ark_ec::{CurveGroup, PrimeGroup, VariableBaseMSM};

fn main() {
    // 1. 用生成元的倍数 G、[2]G 和 [3]G 作为输入，方便手算核对结果。
    // 标量属于 Fr。第 i 个标量乘以第 i 个点，再把所有乘积相加。
    let generator = G1Projective::generator();
    let projective_points = [
        generator,
        generator * Fr::from(2_u64),
        generator * Fr::from(3_u64),
    ];
    let scalars = [2_u64, 3, 4].map(Fr::from);

    // 2. G1 的 msm 接收仿射点，返回射影点。用 CurveGroup::normalize_batch 批量转成仿射点，
    // 并和逐点调用 into_affine 的结果核对顺序。
    let affine_bases = projective_points.map(CurveGroup::into_affine);
    let batch_affine_bases = G1Projective::normalize_batch(&projective_points);
    assert_eq!(batch_affine_bases.as_slice(), &affine_bases);
    let result = G1Projective::msm(&batch_affine_bases, &scalars).expect("点与标量的数量相同");
    // 库对照。用逐项乘加核对 msm 的结果。
    let separate_sum = projective_points[0] * scalars[0]
        + projective_points[1] * scalars[1]
        + projective_points[2] * scalars[2];
    let same_result = result == separate_sum;
    assert!(same_result);
    println!("MSM 与逐项标量乘法后相加一致：{same_result}");

    // 3. 合并 G 的倍数手算 2 + 3 × 2 + 4 × 3 = 20。
    assert_eq!(result, generator * Fr::from(20_u64));
    println!("手算核对：2G + 3(2G) + 4(3G) = 20G");

    // 4. 删减标量输入，保留所有点。msm 返回 Err，里面的数是两个长度中的较小值。
    let fewer_scalars = &scalars[..2];
    let mismatch = G1Projective::msm(&affine_bases, fewer_scalars);
    assert_eq!(mismatch, Err(2));
    let shorter_length = mismatch.expect_err("两组输入的长度不同");
    println!(
        "长度不一致：{} 个点、{} 个标量，返回 Err({shorter_length})",
        affine_bases.len(),
        fewer_scalars.len()
    );

    // msm_unchecked 只计算两组输入的可配对部分，其长度取两组输入中较短的一个。
    // 取消这组注释，观察截短输入后仍得到曲线点的情形，再恢复注释。
    // let partial_sum = G1Projective::msm_unchecked(&affine_bases, fewer_scalars);
    // assert_eq!(partial_sum, generator * Fr::from(8_u64));
    // assert_ne!(partial_sum, result);
}

// 练习（先手算，再修改断言，最后运行核对）
// 1. 把第二个标量改成 0，预测原来对应 2G 的那一项会变成什么。
// 2. 交换前两个标量，手算新的结果。再把前两个点也交换，检查结果是否恢复。
//
// 接口练习
// 导入 ark_ff::AdditiveGroup，用 G1Projective::ZERO 替换第二个射影点。
// 再调用 normalize_batch 和 msm，预测和会变成哪一个倍点。
// 用两个仿射点和三个标量分别调用 msm 和 msm_unchecked，比较错误值与截短后得到的群元素。
//
// 第 A11 课会用 G1 和 G2 的点计算双线性配对。
