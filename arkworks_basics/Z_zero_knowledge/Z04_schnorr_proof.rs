// 第 Z04 课　Schnorr 知识证明
// 运行：cargo run --example Z04_schnorr_proof
// 前置：第 A10a 课的标量乘法、第 Z01 课的随机标量和第 Z03 课的承诺。
// 目标：按顺序模拟证明者和验证者，用 sG = R + cY 核对响应，解释为何要先发 R。
// 先想：如果验证者先给出挑战 c，能否只用公开点 Y 构造通过检查的 R 和 s？
//
// 预期输出（不含 Cargo 提示）
// 手算核对：5 + 7 × 3 = 26，验证通过
// 交互顺序：承诺 R → 挑战 c → 响应 s
// 诚实响应通过验证：true
// 只把响应加 1，验证通过：false
// 预先知道挑战时，仅凭公开点也能构造满足等式的记录

#[path = "../shared/schnorr.rs"]
mod schnorr;

use ark_bls12_381::{Fr, G1Projective};
use ark_ec::PrimeGroup;
use ark_ff::{AdditiveGroup, Field, UniformRand};
use rand::rngs::OsRng;
use schnorr::{ProverRound, random_nonzero_scalar, verify_response};

fn main() {
    check_small_example();

    // 公开陈述是“我知道一个 x 使 Y = xG”。验证者知道 G 和 Y，证明者持有 x。
    let witness = random_nonzero_scalar();
    let public = G1Projective::generator() * witness;

    // 1. 证明者抽取新鲜的临时标量 k，发送 R = kG。这里的 R 是本轮首条消息，
    // 不含见证 x，也不要求像 Z03 那样在最后公开盲因子。
    let round = ProverRound::start();
    let commitment = round.commitment();

    // 2. 验证者先收到 R，再独立、均匀地抽取 c 并发回。挑战取自整个 Fr。
    let challenge = Fr::rand(&mut OsRng);

    // 3. 证明者发送 s = k + cx。respond 消耗 round，k 始终留在证明者本地。
    let response = round.respond(witness, challenge);
    println!("交互顺序：承诺 R → 挑战 c → 响应 s");

    // 4. 验证者没有 x 或 k。核对等式时只用 Y 和三条消息。
    let valid = verify_response(public, commitment, challenge, response);
    assert!(valid);
    println!("诚实响应通过验证：{valid}");

    let altered = verify_response(public, commitment, challenge, response + Fr::ONE);
    assert!(!altered);
    println!("只把响应加 1，验证通过：{altered}");

    simulate_transcript(public);
}

fn check_small_example() {
    // 只用于手算。真实的一轮要保密 k，不能照搬这些公开数字。
    let g = G1Projective::generator();
    let [x, k, c] = [3, 5, 7].map(Fr::from);
    let s = k + c * x;
    assert_eq!(s, Fr::from(26));
    assert!(verify_response(g * x, g * k, c, s));
    println!("手算核对：5 + 7 × 3 = {s}，验证通过");
}

fn simulate_transcript(public: G1Projective) {
    // 先选 c 和 s，再倒推 R = sG − cY。模拟器无需知道 x。
    // 固定 c 后，均匀选择 s 对应均匀的 k = s − cx。与本课一致，排除 R 为单位元。
    let challenge = Fr::rand(&mut OsRng);
    let g = G1Projective::generator();
    loop {
        let response = Fr::rand(&mut OsRng);
        let commitment = g * response - public * challenge;
        if commitment != G1Projective::ZERO {
            assert!(verify_response(public, commitment, challenge, response));
            break;
        }
    }
    println!("预先知道挑战时，仅凭公开点也能构造满足等式的记录");
}

// 模拟展示了诚实验证者零知识的思路。真实交互中，发出 R 后就不能再按 c 改写它。
// 若同一个 R 能回答两个不同的挑战，两个响应相减得到 s₁ − s₂ = (c₁ − c₂)x。
// 这说明了知识提取的直觉，也解释了为何临时标量绝不能跨轮复用。
//
// 练习
// 1. 在手算例中固定 R、s，只把 c 从 7 改成 8，预测等式两边相差哪个点。
// 2. 把两次 round.respond 放在一起，执行 cargo check，指出所有权在哪一行转移。
//
// 接口练习
// 用 G1Projective::msm 验证 sG − cY = R。回顾 A10b 的仿射点输入和长度要求。
// 下一课让双方从公开记录重算挑战，从证明中省去验证者发送 c 的步骤。
