// 第 Z01 课　随机标量
// 运行：cargo run --example Z01_random_scalars
// 前置：第 A03 课的域元素和第 Z00 课的公开输入与见证。
// 目标：区分重放测试序列和生成新随机数，按用途选择是否允许零。
// 先想：把生成器的种子公开后，只隐藏抽到的数还有用吗？
//
// 预期输出（不含 Cargo 提示）
// 重置相同种子，三个标量逐项相等：true
// 从同一种子重放前两次抽样，得到相同的第二项
// 系统随机源采样：非零标量与其逆元的乘积为 1

use ark_bls12_381::Fr;
use ark_ff::{Field, UniformRand, Zero};
use rand::{
    SeedableRng,
    rngs::{OsRng, StdRng},
};

fn main() {
    // 1. StdRng 保存内部状态。每次 rand 都会推进状态，重置种子则回到起点。
    // 这里只比较同一版本、同一环境、同一调用顺序的结果，不固定跨版本的输出字节。
    let seed = [42; 32];
    let mut test_rng = StdRng::from_seed(seed);
    let samples: [Fr; 3] = std::array::from_fn(|_| Fr::rand(&mut test_rng));
    let mut replay_rng = StdRng::from_seed(seed);
    let replay: [Fr; 3] = std::array::from_fn(|_| Fr::rand(&mut replay_rng));
    assert_eq!(samples, replay);
    println!("重置相同种子，三个标量逐项相等：{}", samples == replay);

    // 2. 知道这个公开种子的人也能复现“秘密”值。丢掉第一项并不能保密。
    let mut observer = StdRng::from_seed(seed);
    let _first = Fr::rand(&mut observer);
    let second = Fr::rand(&mut observer);
    assert_eq!(second, samples[1]);
    println!("从同一种子重放前两次抽样，得到相同的第二项");

    // 3. OsRng 从操作系统获取随机性。用库在 Fr 上均匀采样，不对随手取的整数直接取模。
    // Fr 包含 0。本次要演示求逆，只在抽到 0 时重抽，保留所有非零值的等概率性。
    let mut rng = OsRng;
    let mut scalar = Fr::rand(&mut rng);
    while scalar.is_zero() {
        scalar = Fr::rand(&mut rng);
    }
    let inverse = scalar.inverse().expect("已排除零元素");
    assert_eq!(scalar * inverse, Fr::ONE);
    println!("系统随机源采样：非零标量与其逆元的乘积为 1");
}

// 练习
// 1. 在 replay_rng 上额外抽一次，再构造 replay。应当把哪两段切片拿来比较？
// 2. 写出“两个独立样本一定不同”这个断言的问题。为什么本课核对代数性质？
//
// 接口练习
// 用 StdRng::from_seed(seed) 分别生成两组样本，比较三次 Fr::rand 与
// std::array::from_fn 的结果。借用同一个生成器和在闭包内反复重置种子有何区别？
//
// Z02 需要随机字节，Z03 的盲因子取自整个 Fr，Z04 的临时标量则要求非零。
