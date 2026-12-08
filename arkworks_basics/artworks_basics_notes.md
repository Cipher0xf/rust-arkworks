# arkworks 基础教学提纲

这组课程接在 `rust_basics` 之后。先学习整数数论、有限域上的矩阵与多项式，以及曲线群，再用 Rust 库练习加解密与签名，最后用这些工具理解零知识证明。需要复习泛型、trait、`Result` 或测试时，可以查阅 [Rust 基础手册](../rust_basics/rust_basics_notes.md)。

贯穿 A 组和 Z 组的练习是 `x² = y`。先在 BLS12-381 的标量域 `Fr` 中用 `x = 3` 算出 `y = 9`，再把 `x` 作为私有见证、`y` 作为公开输入，分别用 R1CS 和 PLONK 的门来表达这个关系。

## 课程索引

### A 基础与代数工具

#### 整数数论与有限域

跑通 Cargo 示例后，从整数同余学起。用扩展欧几里得算法判断逆元何时存在，用快速模幂检验素性和群元素的阶，再把质数模运算放到 `Fr` 中练习。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| A00 项目入门 | [A00_arkworks_setup.rs](A_algebra/A00_arkworks_setup.rs) | Rust 基础 | 认识 `ark-ff` 和曲线实现 crate，用 BLS12-381 的标量域 `Fr` 做一次加法，跑通第一个 Cargo 示例。 |
| A01 整数模运算与 CRT | [A01_integer_modular_arithmetic.rs](A_algebra/A01_integer_modular_arithmetic.rs) | A00、Rust 基础 | 手写 GCD、带溢出检查的 LCM、扩展 GCD 和平方–乘法。核对 Bézout 等式、复合模数下的逆元，以及中国剩余定理合并同余式的结果。 |
| A02 素性检验、欧拉函数与原根 | [A02_primes_and_primitive_roots.rs](A_algebra/A02_primes_and_primitive_roots.rs) | A01 | 用试除分解和计算 `φ(n)`，比较 `561` 的费马检验与一轮 Miller–Rabin。分解 `p−1`，用模幂验证元素的阶和原根，再构造供 FFT 使用的单位根。 |
| A03 有限域 | [A03_finite_fields.rs](A_algebra/A03_finite_fields.rs) | A00、A01 | 学习模运算、乘法逆元和 `Field` trait。算出 `3² = 9`，检查非零元素与其逆元相乘得到 `1`，再观察 `0` 求逆的结果。 |

#### 线性代数、多项式与编码

第 A05a 课从系数计算求值，第 A05b 课用插值从求值恢复系数。第 A06 课把第 A01 课的欧几里得算法推广到多项式。接着用 FFT 在两种表示间转换，再用 RS 码练习编码和恢复。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| A04 有限域向量与矩阵 | [A04_field_matrices.rs](A_algebra/A04_field_matrices.rs) | A03 | 学习点积、矩阵与向量的乘法、秩和高斯消元。观察换行、无解和多个解的情形，再从自由变量求一个特解 `x₀` 与零空间基，分别核对 `Ax₀ = b` 和 `Av = 0`。 |
| A05a 一元多项式 | [A05a_polynomials.rs](A_algebra/A05a_polynomials.rs) | A03 | 用 `ark-poly` 表示有限域上的一元多项式，区分系数和求值结果。把 `t² + 2t + 1` 在 `t = 3` 处的库函数结果与手算结果 `16` 对照。 |
| A05b 插值与消失多项式 | [A05b_interpolation_and_vanishing.rs](A_algebra/A05b_interpolation_and_vanishing.rs) | A05a | 用拉格朗日插值从求值表恢复多项式。在求值域 `H` 上构造消失多项式 `Z_H`，验证在 `H` 上处处为零的多项式可被 `Z_H` 整除，再改动一个点的求值并检查余式。 |
| A06 多项式 GCD 与扩域 | [A06_polynomial_gcd_and_extensions.rs](A_algebra/A06_polynomial_gcd_and_extensions.rs) | A01、A05b | 复用多项式带余除法，手写欧几里得算法并将 GCD 化为首一。检查 `u²+1` 在 `F₇` 上的不可约性，练习二次扩域的运算，再对照 arkworks 的 `Fq2`。 |
| A07 FFT 与 IFFT | [A07_fft.rs](A_algebra/A07_fft.rs) | A02、A05b | 在 `Fr` 中构造由单位根生成的求值域，核对 FFT 与逐点求值，再用 IFFT 恢复补零后的系数。用逐点相乘计算多项式乘积，与朴素乘法对照，并观察域过小时高次项如何回绕。 |
| A08 Reed–Solomon 码（RS 码） | [A08_reed_solomon.rs](A_algebra/A08_reed_solomon.rs) | A04、A05b | 用多项式求值和 Vandermonde 生成矩阵核对 RS(5, 3) 编码。擦除两个已知位置后插值恢复，再复用第 A04 课的消元实现 Welch–Berlekamp 解码，恢复一个位置未知的符号错误并找出其下标。 |
| A09 多线性扩展（MLE） | [A09_multilinear_extension.rs](A_algebra/A09_multilinear_extension.rs) | A05a、A05b | 把二变量函数的四个布尔点值写成求值表，用 `ark-poly` 构造多线性扩展。检查四个布尔点和一个非布尔点的求值。 |

#### 椭圆曲线、配对与序列化

第 A10a 课讲曲线上的点加法和标量乘法，第 A10b 课将多组标量和点合起来做 MSM。准备学习配对时，可以回看第 A06 课的二次扩域，理解 G2 的坐标域。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| A10a 椭圆曲线群 | [A10a_elliptic_curves.rs](A_algebra/A10a_elliptic_curves.rs) | A03 | 区分 G1 的坐标域 `Fq` 和标量域 `Fr`，认识仿射与射影表示。取生成元 `G`，验证 `G + G` 与 `2 · G` 表示同一个点。 |
| A10b 多标量乘法（MSM） | [A10b_msm.rs](A_algebra/A10b_msm.rs) | A10a | 用 `ark-ec` 计算多个标量与曲线点的乘积之和，与逐项标量乘法后相加的结果对照。再用带长度检查的接口验证点数和标量数不一致时会报错。 |
| A11 双线性配对 | [A11_pairing.rs](A_algebra/A11_pairing.rs) | A10a | 认识 BLS12-381 的 `G1`、`G2` 和目标群 `GT`。取 G1 点 `P`、G2 点 `Q` 和标量 `a`，验证 `e(aP, Q) = e(P, aQ)`。 |
| A12 规范序列化 | [A12_serialization.rs](A_algebra/A12_serialization.rs) | A03、A10a | 用 `ark-serialize` 将一个域元素和一个 G1 点编码为字节，再解码并比较原值。截断点的编码，观察反序列化错误。 |

### C 常用密码学算法

先用哈希、MAC 和 KDF 认识摘要、认证和派生密钥的用途，再学习对称加密和公钥加密。HPKE 把密钥封装、派生与认证加密组合起来，最后用数字签名练习公钥验签。

| 课程 | 计划文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| C13 哈希、消息认证与密钥派生 | `C_cryptography/C13_hash_mac_and_kdf.rs` | A00 | 用测试向量核对 SHA-256 摘要，用 HMAC-SHA-256 认证消息并检查消息修改后认证失败。用 HKDF 为两个用途派生密钥，观察上下文标签对结果的影响。 |
| C14 对称认证加密（AEAD） | `C_cryptography/C14_aead.rs` | C13 | 用 AES-GCM 和 ChaCha20-Poly1305 做加解密往返。区分密钥、nonce、关联数据（AAD）和认证标签。同一密钥的每次加密使用不同的 nonce，再验证篡改密文或 AAD 会导致解密失败。 |
| C15 RSA 加解密 | `C_cryptography/C15_rsa_oaep.rs` | A01、A02、C13 | 认识模数 `n = pq`、公私钥指数和模幂。用库的 RSA-OAEP 接口加密短消息，验证正确密钥能解密，换用另一把私钥时失败。 |
| C16 ElGamal 加解密 | `C_cryptography/C16_elgamal.rs` | A10a | 用 `ark-crypto-primitives` 对曲线点加密，观察临时标量如何参与计算。用不同临时标量加密同一个点，检查密文不同、解密恢复的点相同。 |
| C17 公钥混合加密（HPKE） | `C_cryptography/C17_hpke.rs` | A10a、C13、C14 | 用基于 X25519 的 HPKE 套件认识密钥封装（KEM）、密钥派生（KDF）和 AEAD 如何协作。用接收方公钥加密，检查正确的私钥能解密，换成另一把私钥时失败。 |
| C18 数字签名 | `C_cryptography/C18_digital_signatures.rs` | A10a、C13、C15 | 分别用 Ed25519、ECDSA（P-256）和 RSA-PSS 对消息签名，用各自的公钥验签。改动消息或换用同算法的另一把公钥，检查验签结果。 |

### Z 常用零知识证明协议

先用 Schnorr 学习知识证明的消息流程，再把平方关系写成 R1CS 电路并跑通 Groth16。KZG 和求值域工具为 PLONK 做准备，多线性扩展则引出独立的 sum-check 练习。

| 课程 | 计划文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| Z19 Schnorr 知识证明 | `Z_zero_knowledge/Z19_schnorr_proof.rs` | A10a | 用曲线点关系 `Y = xG` 学习交互式的承诺、挑战和响应。验证诚实响应，随后单独改动响应并检查拒绝结果。 |
| Z20 Fiat–Shamir 与交互记录（transcript） | `Z_zero_knowledge/Z20_fiat_shamir.rs` | A12、C13、Z19 | 用协议标签、公开陈述和承诺的规范编码派生 Schnorr 挑战。让证明方和验证方重算同一挑战，再改动公开陈述并试验原证明的验证结果。 |
| Z21 R1CS 约束 | `Z_zero_knowledge/Z21_r1cs_constraints.rs` | A04 | 用矩阵与向量的乘法读懂 R1CS 的系数矩阵 `A`、`B`、`C`，再用 `ark-relations` 把 `x · x = y` 写成一条约束。保持 `y = 9`，分别用 `x = 3` 和 `x = 4` 检查约束是否满足。 |
| Z22 电路变量与约束组件 | `Z_zero_knowledge/Z22_r1cs_gadgets.rs` | Z21 | 用 `ark-r1cs-std` 的域变量重写第 Z21 课的电路。区分常量、公开输入和私有见证，比较两种写法的约束检查结果。 |
| Z23 Groth16 证明与验证 | `Z_zero_knowledge/Z23_groth16.rs` | A11、Z22 | 用第 Z22 课的电路完成参数生成、证明生成和验证。先用 `y = 9` 验证，再保留原证明并改用 `y = 10`，确认验证无法通过。 |
| Z24 KZG 多项式承诺 | `Z_zero_knowledge/Z24_kzg_commitment.rs` | A05a、A10b、A11 | 理解结构化参考串（SRS）与次数上界。用 `ark-poly-commit` 的 `MarlinKZG10` 变体对 `f` 作承诺，在 `z` 处开启并验证求值 `v = f(z)`，随后仅改动声称的 `v` 并检查验证结果。 |
| Z25 PLONK 算术化 | `Z_zero_knowledge/Z25_plonk_arithmetization.rs` | A05b、A07、Z21 | 将 `x² = y` 拆成乘法门 `a · b = c`、复制约束 `a = b` 和公开输入约束 `c = y`。认识选择器和置换，再用 `a = 1`、`b = c = y = 9` 检查乘法门通过而复制约束失败的情形。 |
| Z26 PLONK 证明与验证 | `Z_zero_knowledge/Z26_plonk_proof.rs` | Z20、Z23、Z24、Z25 | 对照原版 PLONK，追踪置换约束、商多项式和求值开启在证明流程中的作用。用采用 KZG 的 Rust 实现生成平方关系证明，以 `y = 9` 验证，再改成 `y = 10` 检查拒绝结果，并和 Groth16 的电路与参数接口对照。 |
| Z27 Sum-check 协议 | `Z_zero_knowledge/Z27_sum_check.rs` | A09 | 枚举 `f(a,b) = a + 2b + 3ab` 在四个布尔点的值，得到总和 `9`。模拟交互式 sum-check，检查每轮次数上界及 `g(0) + g(1)` 与当前声明的一致性，最后将末轮结果与原多项式在随机挑战点的值对照。保留首轮消息，把总和改成 `10`，检查第一轮是否拒绝。 |

继续往下可以从第 Z24 课延伸到批量开启或 IPA 多项式承诺，从第 Z27 课延伸到 GKR，观察 sum-check 如何用于分层电路的验证。第 Z20 课之后也可选做 Schnorr 签名，比较消息如何参与挑战计算。[`ark-crypto-primitives` 的 Schnorr 签名模块](https://docs.rs/crate/ark-crypto-primitives/0.5.0/source/src/signature/)

## 每课怎么学

1. 看文件顶部的前置知识、目标和预期输出，先用简单的输入手算一遍。
2. 运行示例，用手算结果、朴素实现或标准测试向量核对输出。手写步骤旁的注释标出可以查阅的库接口及适用条件。
3. 每次只改一个输入，观察解码、认证、约束检查或证明验证在哪一步失败。
4. 用断言保留关键结果。涉及验证的练习同时覆盖预期的接受和拒绝结果。

## 项目组织与实现顺序

- A、C、Z 三组课程分别放在 `A_algebra/`、`C_cryptography/` 和 `Z_zero_knowledge/` 下。已实现的课程各有一个带 `main` 的 `.rs` 文件，并在根目录 `Cargo.toml` 中用 `[[example]]` 注册。
- A 组使用 arkworks 0.5。从根目录执行 `cargo run --example A00_arkworks_setup` 可运行第 A00 课。运行其他示例时，用对应文件名去掉 `.rs` 作为示例名。
- 第 A01、A02 课使用标准整数类型，并共用平方–乘法。[整数模幂实现](A_algebra/integer_modular.rs)
- 第 A04 课的高斯–约当消元也用于第 A08 课构造的有限域方程组。[有限域消元实现](A_algebra/field_linalg.rs)
- 第 C13～C18 课按算法选用 RustCrypto、`hpke`、`ed25519-dalek` 和 `ark-crypto-primitives` 等库的接口。
- 第 Z21、Z22 课先独立验证约束，再接入第 Z23 课的 Groth16。第 Z26 课可用 `dusk-plonk` 作为端到端实现的候选，实施时标明库版本、曲线和参数来源。第 Z27 课可在完成第 A09 课后独立实现。

## 参考资料

- 有限域、曲线群、多项式和序列化。[arkworks Algebra](https://github.com/arkworks-rs/algebra)
- 欧几里得算法、CRT、欧拉函数与原根。[MIT 数论讲义](https://ocw.mit.edu/courses/18-781-theory-of-numbers-spring-2012/resources/lecture-notes/)
- 求值域、FFT 和消失多项式。[`ark-poly` 的 `EvaluationDomain` 文档](https://docs.rs/ark-poly/0.5.0/ark_poly/domain/trait.EvaluationDomain.html)
- Reed–Solomon 码的定义与解码。[华盛顿大学编码理论讲义](https://homes.cs.washington.edu/~anuprao/pubs/codingtheory/lecture4.pdf)
- BLS12-381 的类型与域参数。[`ark-bls12-381` 文档](https://docs.rs/ark-bls12-381/0.5.0/ark_bls12_381/)
- 常用加密与签名的库接口。[RustCrypto](https://github.com/RustCrypto)、[`ed25519-dalek` 文档](https://docs.rs/ed25519-dalek/)、[`p256` 文档](https://docs.rs/p256/)
- RSA-OAEP、RSA-PSS、ElGamal 与混合加密。[PKCS #1 v2.2（RFC 8017）](https://www.rfc-editor.org/rfc/rfc8017.html)、[`ark-crypto-primitives` 加密模块](https://docs.rs/crate/ark-crypto-primitives/0.5.0/source/src/encryption/)、[HPKE 规范（RFC 9180）](https://www.rfc-editor.org/rfc/rfc9180.html)
- 约束系统与电路组件。[`ark-relations` 的 R1CS 文档](https://docs.rs/ark-relations/0.5.1/ark_relations/r1cs/)、[`ark-r1cs-std` 文档](https://docs.rs/ark-r1cs-std/0.5.0/ark_r1cs_std/)
- Groth16 与 KZG 的 Rust 实现。[arkworks Groth16](https://github.com/arkworks-rs/groth16)、[`ark-poly-commit` 接口与示例](https://docs.rs/ark-poly-commit/latest/ark_poly_commit/)
- PLONK 的算术化、置换论证及 Rust 实现。[PLONK 论文](https://eprint.iacr.org/2019/953)、[Dusk PLONK](https://github.com/dusk-network/plonk)
- 多线性扩展、sum-check、Fiat–Shamir 和 GKR。[Justin Thaler《Proofs, Arguments, and Zero-Knowledge》](https://people.cs.georgetown.edu/jthaler/ProofsArgsAndZK.html)、[arkworks Sumcheck](https://github.com/arkworks-rs/sumcheck)
