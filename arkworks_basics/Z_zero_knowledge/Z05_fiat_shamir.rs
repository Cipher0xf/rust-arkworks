// 第 Z05 课　Fiat–Shamir 与交互记录（transcript）
// 运行：cargo run --example Z05_fiat_shamir
// 前置：第 A12 课的规范序列化、第 C01a 课的分段哈希和第 Z04 课的 Schnorr 等式。
// 目标：用协议标签、上下文和公开点派生挑战，让验证者仅凭公开输入和证明独立验证。
// 先想：沿用原证明，只改公开点 Y 或上下文，验证者还会算出同一个挑战吗？
//
// 预期输出（不含 Cargo 提示）
// 固定记录：Y = 3G、R = 5G，挑战与参考值一致
// 证明只发送 (R, s)，双方重算的挑战相同
// 原公开点与上下文，验证通过：true
// 只改公开点，验证通过：false
// 只改上下文，验证通过：false
// 只改响应，验证通过：false

#[path = "../shared/schnorr.rs"]
mod schnorr;

use ark_bls12_381::{Fr, G1Projective};
use ark_ec::PrimeGroup;
use ark_ff::{Field, MontFp, PrimeField};
use ark_serialize::CanonicalSerialize;
use schnorr::{ProverRound, random_nonzero_scalar, verify_response};
use sha2::{Digest, Sha512};

// 本课自定义的教学编码。标签固定协议、群、哈希和版本，双方必须逐字节一致。
const DOMAIN: &[u8] = b"rust-arkworks/Z05/Schnorr/BLS12381G1/SHA512/v1";

struct Proof {
    commitment: G1Projective,
    response: Fr,
}

fn main() {
    let context = b"lesson-05/group-A";
    check_reference_transcript();

    let witness = random_nonzero_scalar();
    let public = G1Projective::generator() * witness;

    // 1. 证明者先固定 R，再计算 c。与 Z04 一样，生成每份证明都需要新的 k。
    let round = ProverRound::start();
    let commitment = round.commitment();
    let prover_challenge = derive_challenge(context, public, commitment);
    let proof = Proof {
        commitment,
        response: round.respond(witness, prover_challenge),
    };

    // 2. 为展示双方的中间结果，在本地做一次对照。验证接口本身不接收挑战值。
    let verifier_challenge = derive_challenge(context, public, proof.commitment);
    assert_eq!(prover_challenge, verifier_challenge);
    println!("证明只发送 (R, s)，双方重算的挑战相同");

    let valid = verify(context, public, &proof);
    assert!(valid);
    println!("原公开点与上下文，验证通过：{valid}");

    // 3. 保留同一份证明，分别换掉公开陈述和上下文。−Y 是另一个非零点。
    assert_ne!(
        derive_challenge(context, -public, commitment),
        prover_challenge
    );
    let changed_public = verify(context, -public, &proof);
    assert!(!changed_public);
    println!("只改公开点，验证通过：{changed_public}");

    let other_context = b"lesson-05/group-B";
    assert_ne!(
        derive_challenge(other_context, public, commitment),
        prover_challenge
    );
    let changed_context = verify(other_context, public, &proof);
    assert!(!changed_context);
    println!("只改上下文，验证通过：{changed_context}");

    // 4. s 在派生挑战之后才产生。只改 s 不影响 c，但会破坏验证等式。
    let altered = Proof {
        commitment,
        response: proof.response + Fr::ONE,
    };
    let changed_response = verify(context, public, &altered);
    assert!(!changed_response);
    println!("只改响应，验证通过：{changed_response}");
}

fn verify(context: &[u8], public: G1Projective, proof: &Proof) -> bool {
    let challenge = derive_challenge(context, public, proof.commitment);
    verify_response(public, proof.commitment, challenge, proof.response)
}

fn derive_challenge(context: &[u8], public: G1Projective, commitment: G1Projective) -> Fr {
    // transcript 按协议顺序记录挑战产生前双方都知道的内容。标签固定，上下文长度可变，
    // 用 8 字节大端长度标出边界。三个点依次为 G、Y、R，均用 A12 的 48 字节压缩编码。
    let mut hash = Sha512::new();
    hash.update(DOMAIN);
    hash.update((context.len() as u64).to_be_bytes());
    hash.update(context);

    let mut encoded = Vec::new();
    for point in [G1Projective::generator(), public, commitment] {
        point.serialize_compressed(&mut encoded).expect("写入 Vec");
    }
    hash.update(encoded);

    // 将 512 位摘要按大端整数解释后模 Fr 的阶。比模数多出的位数使取模偏差很小。
    // 直接把一个 256 位摘要模这个约 255 位的素数，偏差会明显得多。
    Fr::from_be_bytes_mod_order(&hash.finalize())
}

fn check_reference_transcript() {
    // 沿用 Z04 的手算点，改由哈希给出挑战。这里只检验编码，不用公开的 k 生成真实证明。
    // 参考值用独立的仿射点运算和 SHA-512 算出。记录长度为 46 + 8 + 17 + 3×48 = 215 字节。
    let g = G1Projective::generator();
    let public = g * Fr::from(3);
    let commitment = g * Fr::from(5);
    let context = b"lesson-05/group-A";
    let expected: Fr =
        MontFp!("41988975515087878592393391056978748209539975119237940963716680656143222949168");
    assert_eq!(derive_challenge(context, public, commitment), expected);
    assert_ne!(derive_challenge(context, public, -commitment), expected);
    println!("固定记录：Y = 3G、R = 5G，挑战与参考值一致");
}

// Z04 的模拟器可以先选 c，再倒推 R。本课的 c 依赖 R，改写 R 后必须重新计算挑战。
// Fiat–Shamir 的安全分析通常使用随机预言机模型。几次通过或拒绝只检验本例的实现。
//
// 练习
// 1. 在验证端交换 Y、R 的编码顺序，观察哪个断言最先失败。
// 2. 保持上下文不变，换一个非零 R 并保留原响应，比较新旧挑战与验证结果。
//
// 接口练习
// 用 Sha512::digest 对完整记录一次性求摘要，与 update 和 finalize 的结果比较。
// 再复习 A12，说明读取外部证明时，为什么还要检查点、标量的编码及是否有剩余字节。
