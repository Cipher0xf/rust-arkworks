# arkworks 基础教学提纲

这组课程接在 `rust_basics` 之后。先用 arkworks 做有限域、椭圆曲线和多项式运算，再把一个等式写成电路，完成 Groth16 的证明生成和验证。需要复习泛型、trait、`Result` 或测试时，可以查阅 [Rust 基础手册](../rust_basics/rust_basics_notes.md)。

主线练习是用私有见证 `x` 和公开输入 `y` 表达关系 `x² = y`。先在 BLS12-381 的标量域 `Fr` 中用 `x = 3` 算出 `y = 9`，再把同一个域上的乘法写成约束，最后让验证者用公开的 `y` 检查证明。

## 课程索引

| 课程 | 计划文件 | 学习重点与随堂验证 |
| --- | --- | --- |
| 01 项目入门 | `01_arkworks_setup.rs` | 认识 `ark-ff` 和曲线实现 crate，用 BLS12-381 的标量域 `Fr` 做一次加法，跑通第一个 Cargo 示例。 |
| 02 有限域 | `02_finite_fields.rs` | 学习模运算、乘法逆元和 `Field` trait。算出 `3² = 9`，检查非零元素与其逆元相乘得到 `1`，再观察 `0` 求逆的结果。 |
| 03 椭圆曲线群 | `03_elliptic_curves.rs` | 区分 G1 的坐标域 `Fq` 和标量域 `Fr`，认识仿射与射影表示。取生成元 `G`，验证 `G + G` 与 `2 · G` 表示同一个点。 |
| 04 序列化 | `04_serialization.rs` | 用 `ark-serialize` 将 G1 点压缩为字节，再解码并比较原值。截断字节，观察反序列化错误。 |
| 05 多项式 | `05_polynomials.rs` | 用 `ark-poly` 表示有限域上的一元多项式，区分系数和求值结果。把 `t² + 2t + 1` 在 `t = 3` 处的库函数结果与手算结果 `16` 对照。 |
| 06 R1CS 约束 | `06_r1cs_constraints.rs` | 在 `ark-relations` 中把 `x · x = y` 写成一条约束。保持 `y = 9`，分别用 `x = 3` 和 `x = 4` 检查约束是否满足。 |
| 07 电路变量与约束组件 | `07_r1cs_gadgets.rs` | 用 `ark-r1cs-std` 的域变量重写第 6 课的电路。区分常量、公开输入和私有见证，比较两种写法的约束检查结果。 |
| 08 Groth16 证明与验证 | `08_groth16.rs` | 用第 7 课的电路完成参数生成、证明生成和验证。先用 `y = 9` 验证，再保留原证明并改用 `y = 10`，确认验证无法通过。 |

第 1～5 课建立读懂库类型和 API 所需的代数基础。第 6 课开始搭建电路，先检查约束，再接入证明系统。FFT 和双线性配对可以留到跑通主线后再学。

## 每课怎么学

1. 看文件顶部的前置知识、目标和预期输出，先用简单的输入手算一遍。
2. 运行示例，对照输出，留意运算用的是哪个域、哪个群或哪种电路变量。
3. 改一个输入再运行，区分解码错误、约束不满足和证明验证失败。
4. 用断言保留本课的关键结果，证明示例同时检查正确和错误的公开输入。

## 项目组织与实现顺序

- 每课一个带 `main` 的 `.rs` 文件，按编号放在 `artworks_basics/` 下。沿用 `rust_basics` 的方式，在根目录 `Cargo.toml` 中用 `[[example]]` 注册文件。注册后，从根目录执行 `cargo run --example 01_arkworks_setup` 即可运行第 1 课。
- 先实现第 1、2 课，选定互相兼容的 arkworks crate 版本，再按需引入曲线群运算、序列化、多项式和电路相关依赖。
- 先用第 6、7 课的断言验证电路，再实现第 8 课的证明流程。排查问题时可单独运行约束示例。

## 官方资料

- 有限域、曲线群、多项式和序列化。[arkworks Algebra](https://github.com/arkworks-rs/algebra)
- BLS12-381 的类型与域参数。[`ark-bls12-381` 文档](https://docs.rs/ark-bls12-381/0.5.0/ark_bls12_381/)
- 约束系统与电路组件。[`ark-relations` 的 R1CS 文档](https://docs.rs/ark-relations/0.5.1/ark_relations/r1cs/)、[`ark-r1cs-std` 文档](https://docs.rs/ark-r1cs-std/0.5.0/ark_r1cs_std/)
- 证明系统及其示例。[arkworks Groth16](https://github.com/arkworks-rs/groth16)
