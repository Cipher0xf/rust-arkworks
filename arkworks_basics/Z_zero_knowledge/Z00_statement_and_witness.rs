// 第 Z00 课　公开输入与私有见证
// 运行：cargo run --example Z00_statement_and_witness
// 前置：第 A03 课的有限域与平方运算。
// 目标：分清公开输入 y、见证 x 和关系 x² = y，判断一次检查究竟说明了什么。
// 先想：公开 y = 9 后，能确定证明者选的是 3 还是 −3 吗？
//
// 预期输出（不含 Cargo 提示）
// 公开输入 y = 9
// x = 3，满足 x² = y：true
// x = -3，满足 x² = y：true
// x = 4，满足 x² = y：false
// 固定 x = 3，改用 y = 10：false

use ark_bls12_381::Fr;
use ark_ff::Field;

// 数学上常写 R(y, x)。把公开输入放在前面，私有见证放在后面。
fn satisfies_square(public_y: Fr, witness_x: Fr) -> bool {
    witness_x.square() == public_y
}

fn main() {
    // 1. 公开陈述是“存在一个 Fr 元素 x，使 x² = 9”。见证是满足条件的具体元素。
    let y = Fr::from(9);
    println!("公开输入 y = {y}");

    // 2. 本地演示打印候选整数，便于看清负号。Fr 中的 −3 与 3 是不同的元素。
    // 若把 x 直接交给验证者执行此函数，验证者就看到了选用的见证。
    assert_ne!(Fr::from(3), Fr::from(-3));
    for (candidate, expected) in [(3, true), (-3, true), (4, false)] {
        let satisfied = satisfies_square(y, Fr::from(candidate));
        assert_eq!(satisfied, expected);
        println!("x = {candidate}，满足 x² = y：{satisfied}");
    }

    // 3. 换一边做对照。失败只排除了这个 (y, x) 组合，不能据此断定 y 没有平方根。
    let satisfied = satisfies_square(Fr::from(10), Fr::from(3));
    assert!(!satisfied);
    println!("固定 x = 3，改用 y = 10：{satisfied}");
}

// 上面检查了关系，还没有生成证明。评价证明系统时要分别问三个问题。
// 完备性：陈述为真且双方诚实时，持有合法见证的证明者能否让验证者接受？
// 可靠性：陈述为假时，任何作弊证明者使验证者接受的概率是否足够小？
// 零知识性：仅凭公开信息，模拟器能否生成与验证者真实所见不可区分的记录？
// 另一个问题是知识可靠性。它要求能从成功的证明者提取出见证，Z04 会给出直观例子。
//
// 练习
// 1. 固定 y = 0，分别检查 x = 0 和 −0。为什么这里找不到两个不同的根？
// 2. 把关系改为 x² + x = y，找出 y = 12 时两个不同的见证。
//
// 接口练习
// 调用 y.sqrt()，用 match 处理 Option<Fr>。得到根时用 satisfies_square 核对，
// 不要假定库一定返回正整数 3 对应的根。后续 Z06 会把本课关系写成 R1CS 约束。
