// 第 C01c 课　有限域哈希（Poseidon）
// 在仓库根目录运行 cargo run --example C01c_poseidon
// 前置知识是第 A03 课的有限域运算、第 C01a 课的哈希和第 C01b 课的默克尔树。
// 学习目标是在 BLS12-381 的标量域 Fr 上计算两个元素的 Poseidon 哈希，
// 并用相同参数的参考结果核对输入顺序和二元压缩接口。
//
// 预期输出（不含 Cargo 提示）
// Poseidon(1, 2)：15097507876956563474224915811700428590665428051852057322491674301805944149214
// 两种接口的输出相同：true
// 交换两个输入后摘要不同：true

use ark_bls12_381::Fr;
use ark_crypto_primitives::{
    crh::{
        CRHScheme, TwoToOneCRHScheme,
        poseidon::{CRH, TwoToOneCRH},
    },
    sponge::poseidon::{PoseidonConfig, find_poseidon_ark_and_mds},
};
use ark_ff::{MontFp, PrimeField};

fn main() {
    // 1. 使用 ark-crypto-primitives 0.5.1 的 Fr 测试中 rate = 2 的约束优化参数。
    // 来源是该版本的 src/sponge/test.rs（PoseidonDefaultConfigEntry::new(2, 17, 8, 31, 0)）。
    // https://github.com/arkworks-rs/crypto-primitives/blob/3e85e65f38df14feee1c53310c3966d1063edd43/crypto-primitives/src/sponge/test.rs#L14-L16
    // rate = 2 表示每个吸收块容纳两个域元素，capacity = 1 表示另有一个状态元素。
    // S 盒计算 x^17。全轮对所有状态元素应用 S 盒，部分轮只对第一个元素应用它。
    let rate = 2;
    let capacity = 1;
    let alpha = 17;
    let full_rounds = 8;
    let partial_rounds = 31;
    let skip_matrices = 0;

    // 用库的 Grain LFSR 生成轮常数 ark 和混合矩阵 mds。相同参数可重复生成这些常数。
    let (ark, mds) = find_poseidon_ark_and_mds::<Fr>(
        u64::from(Fr::MODULUS_BIT_SIZE),
        rate,
        full_rounds as u64,
        partial_rounds as u64,
        skip_matrices,
    );
    let parameters =
        PoseidonConfig::new(full_rounds, partial_rounds, alpha, mds, ark, rate, capacity);

    // 2. evaluate 接收 Fr 元素的切片，返回一个 Fr 元素。这里用 [Fr; 2] 固定输入长度。
    // 使用变长输入时，协议应约定能区分长度和用途的输入编码。
    // 以下参考值用独立的整数模运算得到。按库的海绵布局，从状态 (0, 1, 2)
    // 出发，依次加轮常数、应用 S 盒并乘以 mds，取 39 轮后状态中的第二个元素。
    let left = Fr::from(1_u64);
    let right = Fr::from(2_u64);
    let input: [Fr; 2] = [left, right];
    let digest = CRH::<Fr>::evaluate(&parameters, input.as_slice()).expect("计算 Poseidon 摘要");
    let expected: Fr =
        MontFp!("15097507876956563474224915811700428590665428051852057322491674301805944149214");
    assert_eq!(digest, expected);
    println!("Poseidon(1, 2)：{digest}");

    // 3. 把两个输入看成默克尔树的左、右子节点摘要。compress 可将两个同类型的摘要
    // 合为一个父节点摘要。完整树还需要相应的叶子编码，以及叶子与内部节点的域分离。
    let parent = TwoToOneCRH::<Fr>::compress(&parameters, left, right).expect("计算父节点摘要");
    assert_eq!(parent, digest);
    println!("两种接口的输出相同：{}", parent == digest);

    let swapped = TwoToOneCRH::<Fr>::compress(&parameters, right, left).expect("交换子节点后重算");
    let expected_swapped: Fr =
        MontFp!("1314925839129567013421611967959902152760952236669869390035286461892040180566");
    assert_eq!(swapped, expected_swapped);
    assert_ne!(swapped, parent);
    println!("交换两个输入后摘要不同：{}", swapped != parent);
}

// 练习（先预测，再修改断言并运行核对）
// 1. 将两个输入都改为同一个 Fr 元素，检查交换输入后是否还会改变摘要。
// 2. 用两个不同的右节点分别计算父节点摘要，保留左节点并比较结果。
//
// 接口练习
// 导入 sponge 模块的 CryptographicSponge、FieldBasedCryptographicSponge，
// 从 sponge::poseidon 导入 PoseidonSponge，用 new(&parameters) 创建状态，
// 依次调用 absorb(&left) 和 absorb(&right)。
// 用 squeeze_native_field_elements(1)[0] 核对 CRH::evaluate 的结果。
