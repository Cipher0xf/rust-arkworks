// 第 Z13 课　Sum-check 协议
// 运行：cargo run --example Z13_sum_check
// 前置：第 A09 课的多线性扩展、第 Z01 课的域元素采样。
// 目标：把四个布尔点上的求和声明逐轮化为一次求值，检查次数、端点和与最终结果。
// 先想：两个一次多项式在 0 和 1 处的值加起来相同，它们在点 3 处也一定相同吗？
//
// 预期输出（不含 Cargo 提示）
// 布尔点上的值为 [0, 1, 2, 6]，总和为 9
// 第一轮 g₁(t) = 2 + 5t，端点和为 9
// 固定挑战 (2, 3)，声明依次为 9 → 12 → 26
// 伪造末轮消息，端点和通过，最终求值不符
// 随机挑战，两轮检查和最终求值均通过
// 总和改成 10，第一轮拒绝：端点和不符
// 保持端点不变但加入二次项，第一轮拒绝：次数超限

use ark_bls12_381::Fr;
use ark_ff::{AdditiveGroup, Field, UniformRand};
use ark_poly::{
    DenseMultilinearExtension, DenseUVPolynomial, MultilinearExtension, Polynomial,
    univariate::DensePolynomial,
};
use rand::rngs::OsRng;

type Message = DensePolynomial<Fr>;

// 验证者知道目标函数，最后能直接在挑战点求值。每个变量的次数上界都是 1。
fn f(a: Fr, b: Fr) -> Fr {
    a + Fr::from(2) * b + Fr::from(3) * a * b
}

// 证明者用两个端点的值恢复一次或常数多项式，发送系数。
fn line(at_zero: Fr, at_one: Fr) -> Message {
    Message::from_coefficients_slice(&[at_zero, at_one - at_zero])
}

#[derive(Debug, PartialEq)]
enum Rejection {
    DegreeTooHigh,
    WrongSum,
}

fn check_round(claim: Fr, message: &Message) -> Result<(), Rejection> {
    if message.degree() > 1 {
        return Err(Rejection::DegreeTooHigh);
    }
    if message.evaluate(&Fr::ZERO) + message.evaluate(&Fr::ONE) != claim {
        return Err(Rejection::WrongSum);
    }
    Ok(())
}

fn main() {
    // 1. 沿用 A09 的顺序，a 变化最快。枚举只用于教学对照，验证者收到的是求和声明。
    let points = [[0, 0], [1, 0], [0, 1], [1, 1]];
    let values = points.map(|[a, b]| f(Fr::from(a), Fr::from(b)));
    assert_eq!(values, [0, 1, 2, 6].map(Fr::from));
    let claim = Fr::from(9);
    assert_eq!(values.iter().sum::<Fr>(), claim);
    println!("布尔点上的值为 [0, 1, 2, 6]，总和为 {claim}");

    // 2. 证明者先对 b 求和。g₁(t) = f(t, 0) + f(t, 1)，端点分别为 2 和 7。
    let [f00, f10, f01, f11] = values;
    let first = line(f00 + f01, f10 + f11);
    assert_eq!(first.coeffs(), &[Fr::from(2), Fr::from(5)]);
    println!(
        "第一轮 g₁(t) = {} + {}t，端点和为 {claim}",
        first[0], first[1]
    );
    let table = DenseMultilinearExtension::from_evaluations_slice(2, &values);
    replay_by_hand(claim, &first, &table);

    // 3. 真正交互时先收消息并检查，再独立采样挑战。允许采到 0 和 1。
    check_round(claim, &first).expect("首轮次数和端点和正确");
    let r_a = Fr::rand(&mut OsRng);
    let next_claim = first.evaluate(&r_a);

    // 4. 固定 a = r_a，还剩一个变量。证明者发送 g₂(t) = f(r_a, t)。
    let fixed = table.fix_variables(&[r_a]);
    let second = line(fixed[0], fixed[1]);
    check_round(next_claim, &second).expect("第二轮次数和端点和正确");
    let r_b = Fr::rand(&mut OsRng);
    assert_eq!(second.evaluate(&r_b), f(r_a, r_b));
    println!("随机挑战，两轮检查和最终求值均通过");

    // 5. 保留第一轮消息，只改声明。另一次保留声明，给 g₁ 加 t(t − 1)，两个端点都不变。
    assert_eq!(check_round(Fr::from(10), &first), Err(Rejection::WrongSum));
    println!("总和改成 10，第一轮拒绝：端点和不符");
    let extra = Message::from_coefficients_slice(&[Fr::ZERO, -Fr::ONE, Fr::ONE]);
    let quadratic = &first + &extra;
    for t in [Fr::ZERO, Fr::ONE] {
        assert_eq!(quadratic.evaluate(&t), first.evaluate(&t));
    }
    assert_eq!(
        check_round(claim, &quadratic),
        Err(Rejection::DegreeTooHigh)
    );
    println!("保持端点不变但加入二次项，第一轮拒绝：次数超限");
}

// 固定挑战只用于重放手算，不能提前告诉真实交互中的证明者。
fn replay_by_hand(claim: Fr, first: &Message, table: &DenseMultilinearExtension<Fr>) {
    let [a, b] = [2, 3].map(Fr::from);
    check_round(claim, first).unwrap();
    let next_claim = first.evaluate(&a);
    assert_eq!(next_claim, Fr::from(12));

    // 和 A09 相同，固定 a = 2 后，g₂(t) = 2 + 8t。
    let fixed = table.fix_variables(&[a]);
    let second = line(fixed[0], fixed[1]);
    check_round(next_claim, &second).unwrap();
    let result = second.evaluate(&b);
    assert_eq!(result, Fr::from(26));
    assert_eq!(result, f(a, b));
    println!("固定挑战 (2, 3)，声明依次为 {claim} → {next_claim} → {result}");

    // 换成常数 6，两个端点之和仍为 12，但在 b = 3 处会得到 6。
    let forged = line(Fr::from(6), Fr::from(6));
    check_round(next_claim, &forged).unwrap();
    assert_ne!(forged.evaluate(&b), f(a, b));
    println!("伪造末轮消息，端点和通过，最终求值不符");
}

// 基础 sum-check 会公开每一轮的多项式，协议本身不保证零知识。
// 练习
// 1. 手算伪造的常数 6 在哪个挑战点会恰好通过最终检查。为什么要在收到消息后采样？
// 2. 改成先固定 b，再固定 a。求新的首轮多项式，比较两种顺序下的初始总和。
//
// 接口练习
// 在最后一次求值时，再用 table.evaluate(&vec![r_a, r_b]) 和
// table.fix_variables(&[r_a, r_b]).to_evaluations() 核对结果。
