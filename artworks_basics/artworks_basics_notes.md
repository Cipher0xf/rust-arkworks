# arkworks 基础教学提纲

这组课程接在 `rust_basics` 之后。先学习有限域上的矩阵、多项式和曲线群，再用 Rust 库练习加解密与签名，最后用这些工具理解零知识证明。需要复习泛型、trait、`Result` 或测试时，可以查阅 [Rust 基础手册](../rust_basics/rust_basics_notes.md)。

贯穿代数和证明板块的练习是 `x² = y`。先在 BLS12-381 的标量域 `Fr` 中用 `x = 3` 算出 `y = 9`，再把 `x` 作为私有见证、`y` 作为公开输入，分别用 R1CS 和 PLONK 的门来表达这个关系。

## 课程索引

### 一、基础与代数工具

从有限域运算出发，先用矩阵表示线性关系，再用多项式的求值与插值连接 FFT 和 RS 码。学完曲线群及其运算后，用序列化把域元素和曲线点转成可传递的字节。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| 01 项目入门 | [01_arkworks_setup.rs](01_arkworks_setup.rs) | Rust 基础 | 认识 `ark-ff` 和曲线实现 crate，用 BLS12-381 的标量域 `Fr` 做一次加法，跑通第一个 Cargo 示例。 |
| 02 有限域 | [02_finite_fields.rs](02_finite_fields.rs) | 01 | 学习模运算、乘法逆元和 `Field` trait。算出 `3² = 9`，检查非零元素与其逆元相乘得到 `1`，再观察 `0` 求逆的结果。 |
| 03 有限域向量与矩阵 | [03_field_matrices.rs](03_field_matrices.rs) | 02 | 学习点积、矩阵与向量的乘法、秩和高斯消元。在 `Fr` 上用一个需要换行的二元方程组求 `x`，代回验证 `Ax = b`。用秩不足的例子观察何时无解、何时有多个解。 |
| 04 一元多项式 | [04_polynomials.rs](04_polynomials.rs) | 02 | 用 `ark-poly` 表示有限域上的一元多项式，区分系数和求值结果。把 `t² + 2t + 1` 在 `t = 3` 处的库函数结果与手算结果 `16` 对照。 |
| 05 插值与消失多项式 | [05_interpolation_and_vanishing.rs](05_interpolation_and_vanishing.rs) | 04 | 用拉格朗日插值从求值表恢复多项式。在求值域 `H` 上构造消失多项式 `Z_H`，验证在 `H` 上处处为零的多项式可被 `Z_H` 整除，再改动一个点的求值并检查余式。 |
| 06 FFT 与 IFFT | [06_fft.rs](06_fft.rs) | 05 | 在 `Fr` 中构造由单位根生成的求值域。用 `ark-poly` 把系数转为求值，与逐点计算对照，再用 IFFT 恢复补零后的系数。 |
| 07 Reed–Solomon 码（RS 码） | [07_reed_solomon.rs](07_reed_solomon.rs) | 03、05 | 用三个消息元素作为次数小于 `3` 的多项式的系数，在五个互异点求值得到码字。用 Vandermonde 生成矩阵核对编码结果，擦除两个已知位置后从其余三点插值恢复。进阶可用 Welch–Berlekamp 纠正一个位置未知的错误。 |
| 08 多线性扩展（MLE） | [08_multilinear_extension.rs](08_multilinear_extension.rs) | 04、05 | 把二变量函数的四个布尔点值写成求值表，用 `ark-poly` 构造多线性扩展。检查四个布尔点和一个非布尔点的求值。 |
| 09 椭圆曲线群 | [09_elliptic_curves.rs](09_elliptic_curves.rs) | 02 | 区分 G1 的坐标域 `Fq` 和标量域 `Fr`，认识仿射与射影表示。取生成元 `G`，验证 `G + G` 与 `2 · G` 表示同一个点。 |
| 10 多标量乘法（MSM） | [10_msm.rs](10_msm.rs) | 09 | 用 `ark-ec` 计算多个标量与曲线点的乘积之和，与逐项标量乘法后相加的结果对照。再用带长度检查的接口验证点数和标量数不一致时会报错。 |
| 11 双线性配对 | [11_pairing.rs](11_pairing.rs) | 09 | 认识 BLS12-381 的 `G1`、`G2` 和目标群 `GT`。取 G1 点 `P`、G2 点 `Q` 和标量 `a`，验证 `e(aP, Q) = e(P, aQ)`。 |
| 12 规范序列化 | [12_serialization.rs](12_serialization.rs) | 02、09 | 用 `ark-serialize` 将一个域元素和一个 G1 点编码为字节，再解码并比较原值。截断点的编码，观察反序列化错误。 |

### 二、常用密码学算法

先用哈希、MAC 和 KDF 认识摘要、认证和派生密钥的用途，再学习对称加密和公钥加密。HPKE 把密钥封装、派生与认证加密组合起来，最后用数字签名练习公钥验签。

| 课程 | 计划文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| 13 哈希、消息认证与密钥派生 | `13_hash_mac_and_kdf.rs` | 01 | 用测试向量核对 SHA-256 摘要，用 HMAC-SHA-256 认证消息并检查消息修改后认证失败。用 HKDF 为两个用途派生密钥，观察上下文标签对结果的影响。 |
| 14 对称认证加密（AEAD） | `14_aead.rs` | 13 | 用 AES-GCM 和 ChaCha20-Poly1305 做加解密往返。区分密钥、nonce、关联数据（AAD）和认证标签。同一密钥的每次加密使用不同的 nonce，再验证篡改密文或 AAD 会导致解密失败。 |
| 15 RSA 加解密 | `15_rsa_oaep.rs` | 02、13 | 认识模数 `n = pq`、公私钥指数和模幂。用库的 RSA-OAEP 接口加密短消息，验证正确密钥能解密，换用另一把私钥时失败。 |
| 16 ElGamal 加解密 | `16_elgamal.rs` | 09 | 用 `ark-crypto-primitives` 对曲线点加密，观察临时标量如何参与计算。用不同临时标量加密同一个点，检查密文不同、解密恢复的点相同。 |
| 17 公钥混合加密（HPKE） | `17_hpke.rs` | 09、13、14 | 用基于 X25519 的 HPKE 套件认识密钥封装（KEM）、密钥派生（KDF）和 AEAD 如何协作。用接收方公钥加密，检查正确的私钥能解密，换成另一把私钥时失败。 |
| 18 数字签名 | `18_digital_signatures.rs` | 09、13、15 | 分别用 Ed25519、ECDSA（P-256）和 RSA-PSS 对消息签名，用各自的公钥验签。改动消息或换用同算法的另一把公钥，检查验签结果。 |

### 三、常用零知识证明协议

先用 Schnorr 学习知识证明的消息流程，再把平方关系写成 R1CS 电路并跑通 Groth16。KZG 和求值域工具为 PLONK 做准备，多线性扩展则引出独立的 sum-check 练习。

| 课程 | 计划文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| 19 Schnorr 知识证明 | `19_schnorr_proof.rs` | 09 | 用曲线点关系 `Y = xG` 学习交互式的承诺、挑战和响应。验证诚实响应，随后单独改动响应并检查拒绝结果。 |
| 20 Fiat–Shamir 与交互记录（transcript） | `20_fiat_shamir.rs` | 12、13、19 | 用协议标签、公开陈述和承诺的规范编码派生 Schnorr 挑战。让证明方和验证方重算同一挑战，再改动公开陈述并试验原证明的验证结果。 |
| 21 R1CS 约束 | `21_r1cs_constraints.rs` | 03 | 用矩阵与向量的乘法读懂 R1CS 的系数矩阵 `A`、`B`、`C`，再用 `ark-relations` 把 `x · x = y` 写成一条约束。保持 `y = 9`，分别用 `x = 3` 和 `x = 4` 检查约束是否满足。 |
| 22 电路变量与约束组件 | `22_r1cs_gadgets.rs` | 21 | 用 `ark-r1cs-std` 的域变量重写第 21 课的电路。区分常量、公开输入和私有见证，比较两种写法的约束检查结果。 |
| 23 Groth16 证明与验证 | `23_groth16.rs` | 11、22 | 用第 22 课的电路完成参数生成、证明生成和验证。先用 `y = 9` 验证，再保留原证明并改用 `y = 10`，确认验证无法通过。 |
| 24 KZG 多项式承诺 | `24_kzg_commitment.rs` | 04、10、11 | 理解结构化参考串（SRS）与次数上界。用 `ark-poly-commit` 的 `MarlinKZG10` 变体对 `f` 作承诺，在 `z` 处开启并验证求值 `v = f(z)`，随后仅改动声称的 `v` 并检查验证结果。 |
| 25 PLONK 算术化 | `25_plonk_arithmetization.rs` | 05、06、21 | 将 `x² = y` 拆成乘法门 `a · b = c`、复制约束 `a = b` 和公开输入约束 `c = y`。认识选择器和置换，再用 `a = 1`、`b = c = y = 9` 检查乘法门通过而复制约束失败的情形。 |
| 26 PLONK 证明与验证 | `26_plonk_proof.rs` | 20、23、24、25 | 对照原版 PLONK，追踪置换约束、商多项式和求值开启在证明流程中的作用。用采用 KZG 的 Rust 实现生成平方关系证明，以 `y = 9` 验证，再改成 `y = 10` 检查拒绝结果，并和 Groth16 的电路与参数接口对照。 |
| 27 Sum-check 协议 | `27_sum_check.rs` | 08 | 枚举 `f(a,b) = a + 2b + 3ab` 在四个布尔点的值，得到总和 `9`。模拟交互式 sum-check，检查每轮次数上界及 `g(0) + g(1)` 与当前声明的一致性，最后将末轮结果与原多项式在随机挑战点的值对照。保留首轮消息，把总和改成 `10`，检查第一轮是否拒绝。 |

继续往下可以从第 24 课延伸到批量开启或 IPA 多项式承诺，从第 27 课延伸到 GKR，观察 sum-check 如何用于分层电路的验证。第 20 课之后也可选做 Schnorr 签名，比较消息如何参与挑战计算。[`ark-crypto-primitives` 的 Schnorr 签名模块](https://docs.rs/crate/ark-crypto-primitives/0.5.0/source/src/signature/)

## 每课怎么学

1. 看文件顶部的前置知识、目标和预期输出，先用简单的输入手算一遍。
2. 运行示例，用手算结果、朴素实现或标准测试向量核对输出。
3. 每次只改一个输入，观察解码、认证、约束检查或证明验证在哪一步失败。
4. 用断言保留关键结果。涉及验证的练习同时覆盖预期的接受和拒绝结果。

## 项目组织与实现顺序

- 每课一个带 `main` 的 `.rs` 文件，按编号放在 `artworks_basics/` 下，并在根目录 `Cargo.toml` 中用 `[[example]]` 注册。第 01～12 课使用 arkworks 0.5，从根目录执行 `cargo run --example 01_arkworks_setup` 可运行第 01 课。运行其他课时，把示例名换成对应文件去掉 `.rs` 后的名称。
- 第 13～18 课按算法选用 RustCrypto、`hpke`、`ed25519-dalek` 和 `ark-crypto-primitives` 等库的接口。
- 第 21、22 课先独立验证约束，再接入第 23 课的 Groth16。第 26 课可用 `dusk-plonk` 作为端到端实现的候选，实施时标明库版本、曲线和参数来源。第 27 课可在完成第 08 课后独立实现。

## 参考资料

- 有限域、曲线群、多项式和序列化。[arkworks Algebra](https://github.com/arkworks-rs/algebra)
- 求值域、FFT 和消失多项式。[`ark-poly` 的 `EvaluationDomain` 文档](https://docs.rs/ark-poly/0.5.0/ark_poly/domain/trait.EvaluationDomain.html)
- Reed–Solomon 码的定义与解码。[华盛顿大学编码理论讲义](https://homes.cs.washington.edu/~anuprao/pubs/codingtheory/lecture4.pdf)
- BLS12-381 的类型与域参数。[`ark-bls12-381` 文档](https://docs.rs/ark-bls12-381/0.5.0/ark_bls12_381/)
- 常用加密与签名的库接口。[RustCrypto](https://github.com/RustCrypto)、[`ed25519-dalek` 文档](https://docs.rs/ed25519-dalek/)、[`p256` 文档](https://docs.rs/p256/)
- RSA-OAEP、RSA-PSS、ElGamal 与混合加密。[PKCS #1 v2.2（RFC 8017）](https://www.rfc-editor.org/rfc/rfc8017.html)、[`ark-crypto-primitives` 加密模块](https://docs.rs/crate/ark-crypto-primitives/0.5.0/source/src/encryption/)、[HPKE 规范（RFC 9180）](https://www.rfc-editor.org/rfc/rfc9180.html)
- 约束系统与电路组件。[`ark-relations` 的 R1CS 文档](https://docs.rs/ark-relations/0.5.1/ark_relations/r1cs/)、[`ark-r1cs-std` 文档](https://docs.rs/ark-r1cs-std/0.5.0/ark_r1cs_std/)
- Groth16 与 KZG 的 Rust 实现。[arkworks Groth16](https://github.com/arkworks-rs/groth16)、[`ark-poly-commit` 接口与示例](https://docs.rs/ark-poly-commit/latest/ark_poly_commit/)
- PLONK 的算术化、置换论证及 Rust 实现。[PLONK 论文](https://eprint.iacr.org/2019/953)、[Dusk PLONK](https://github.com/dusk-network/plonk)
- 多线性扩展、sum-check、Fiat–Shamir 和 GKR。[Justin Thaler《Proofs, Arguments, and Zero-Knowledge》](https://people.cs.georgetown.edu/jthaler/ProofsArgsAndZK.html)、[arkworks Sumcheck](https://github.com/arkworks-rs/sumcheck)
