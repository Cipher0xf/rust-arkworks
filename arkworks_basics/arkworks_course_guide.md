# arkworks 课程导览

这组课程接在 `rust_basics` 之后。先学习整数数论、有限域上的矩阵与多项式，以及曲线群，再用 Rust 库练习加解密与签名，最后用这些工具理解零知识证明。可从 [Rust 基础课程导览](../rust_basics/rust_course_guide.md) 跳转到示例，或用 [Rust 基础笔记](../rust_basics/rust_notes.pdf) 复习泛型、trait、`Result` 和测试。

贯穿 A 组和 Z 组的练习是 `x² = y`。先在 BLS12-381 的标量域 `Fr` 中用 `x = 3` 算出 `y = 9`，再把 `x` 作为私有见证、`y` 作为公开输入，分别用 R1CS 和 PLONK 的门来表达这个关系。

## 课程索引

### A 基础与代数工具

按任务查找库接口的导入、最小调用和输入条件。[A 组 API 速查](algebra_api_notes.pdf)

#### 整数数论与有限域

跑通 Cargo 示例后，从整数同余学起。用扩展欧几里得算法求模逆，用试除和模幂理解素性检验与乘法阶，再从小模数的手算过渡到 `Fr` 的域运算。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| A00 项目入门 | [A00_arkworks_setup.rs](A_algebra/A00_arkworks_setup.rs) | Rust 基础 | 认识 `ark-ff` 和曲线实现 crate，用 BLS12-381 的标量域 `Fr` 做一次加法，跑通第一个 Cargo 示例。 |
| A01 整数模运算与 CRT | [A01_integer_modular_arithmetic.rs](A_algebra/A01_integer_modular_arithmetic.rs) | A00、Rust 基础 | 手写 GCD、带溢出检查的 LCM、扩展 GCD 和平方–乘法。核对 Bézout 等式、复合模数下的逆元，以及中国剩余定理合并同余式的结果。 |
| A02a 素性检验与因数分解 | [A02a_primality_and_factorization.rs](A_algebra/A02a_primality_and_factorization.rs) | A01 | 用试除分解整数并判断素性。以 `561` 比较费马检验与 Miller–Rabin，再用 `2047` 观察合数也可能通过单轮检验。 |
| A02b 欧拉函数、乘法阶与原根 | [A02b_totient_and_primitive_roots.rs](A_algebra/A02b_totient_and_primitive_roots.rs) | A01、A02a | 从素因子计算 `φ(n)`，分解 `p−1` 并用模幂求乘法阶、判别原根，再构造本原单位根。 |
| A03 有限域 | [A03_finite_fields.rs](A_algebra/A03_finite_fields.rs) | A00、A01 | 学习模运算、乘法逆元和 `Field` trait。算出 `3² = 9`，检查非零元素与其逆元相乘得到 `1`，再观察 `0` 求逆的结果。 |

#### 线性代数、多项式与编码

先用消元求解有限域线性方程组，再学习多项式的系数表示与求值表示。用带余除法把欧几里得算法推广到多项式，用 NTT 在单位根求值域上加速求值和插值，最后用 RS 码串起求值、插值与消元。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| A04 有限域向量与矩阵 | [A04_field_matrices.rs](A_algebra/A04_field_matrices.rs) | A03 | 学习点积、矩阵与向量的乘法、秩和高斯–约当消元。观察换行、唯一解、无解和多解，从消元结果求特解 `x₀` 与零空间的一组基，分别核对 `Ax₀ = b` 和 `Av = 0`。 |
| A05a 一元多项式 | [A05a_univariate_polynomials.rs](A_algebra/A05a_univariate_polynomials.rs) | A03 | 用 `ark-poly` 表示有限域上的一元多项式，区分系数和求值结果。把 `t² + 2t + 1` 在 `t = 3` 处的库函数结果与手算结果 `16` 对照。 |
| A05b 插值与消失多项式 | [A05b_interpolation_and_vanishing.rs](A_algebra/A05b_interpolation_and_vanishing.rs) | A05a | 用 `n` 个互异点的求值插出次数小于 `n` 的唯一多项式。构造点集 `H` 的消失多项式 `Z_H`，通过带余除法检查某个多项式是否在 `H` 上处处为零。 |
| A06 多项式 GCD 与二次扩域 | [A06_polynomial_gcd_and_extensions.rs](A_algebra/A06_polynomial_gcd_and_extensions.rs) | A01、A05b | 复用多项式带余除法，手写欧几里得算法并将非零 GCD 化为首一。检查 `u² + 1` 在 `F₇` 上的不可约性，练习二次扩域的运算，再观察 arkworks 的 `Fq2` 如何表示和计算扩域元素。 |
| A07 数论变换（NTT）与卷积 | [A07_ntt_and_convolution.rs](A_algebra/A07_ntt_and_convolution.rs) | A02b、A05a、A05b | 理解 DFT、FFT 与 NTT 的关系。在 `F₁₇` 中手写基 2 蝶形和逆变换，用手算核对求值与系数，再比较 8 点变换得到的完整多项式乘积和 4 点变换得到的循环卷积。 |
| A08 Reed–Solomon 码（RS 码） | [A08_reed_solomon.rs](A_algebra/A08_reed_solomon.rs) | A04、A05b | 用多项式求值和 Vandermonde 矩阵核对 RS(5, 3) 编码。擦除两个已知位置后插值恢复，再用 Welch–Berlekamp 解码定位并纠正一个位置未知的符号错误。 |
| A09 多线性扩展（MLE） | [A09_multilinear_extension.rs](A_algebra/A09_multilinear_extension.rs) | A05a、A05b | 把二变量函数的四个布尔点值写成求值表，用 `ark-poly` 构造多线性扩展。检查四个布尔点和一个非布尔点的求值。 |

#### 椭圆曲线、配对与序列化

第 A10a 课讲曲线上的点加法和标量乘法，第 A10b 课将多组标量和点合起来做 MSM。准备学习配对时，可以回看第 A06 课的二次扩域，理解 G2 的坐标域。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| A10a 椭圆曲线群 | [A10a_elliptic_curves.rs](A_algebra/A10a_elliptic_curves.rs) | A03 | 区分 G1 的坐标域 `Fq` 和标量域 `Fr`，认识仿射与射影表示。取生成元 `G`，验证 `G + G` 与 `2 · G` 表示同一个点。 |
| A10b 多标量乘法（MSM） | [A10b_msm.rs](A_algebra/A10b_msm.rs) | A10a | 用 `ark-ec` 计算多个标量与曲线点的乘积之和，与逐项标量乘法后相加的结果对照。再用带长度检查的接口验证点数和标量数不一致时会报错。 |
| A11 双线性配对 | [A11_pairing.rs](A_algebra/A11_pairing.rs) | A10a | 认识 BLS12-381 的 `G1`、`G2` 和目标群 `GT`。取 G1 点 `P`、G2 点 `Q` 和标量 `a`，验证 `e(aP, Q) = e(P, aQ)`。 |
| A12 规范序列化 | [A12_canonical_serialization.rs](A_algebra/A12_canonical_serialization.rs) | A03、A10a | 用 `ark-serialize` 将域元素和 G1 点编码为字节，再用匹配的格式解码。比较点的压缩与未压缩编码，确认截断输入被拒绝，并检查解码后的剩余字节。 |

### C 常用密码学算法

按任务查阅库接口的导入、最小调用、输入条件和对应练习。[C 组 API 速查](cryptography_api_notes.pdf)

先用哈希计算摘要和验证默克尔树路径，再用 HMAC 和 HKDF 学习消息认证与密钥派生。对称加密从分组密码和流密码讲到 AEAD，随后用 X25519、HKDF 和 AEAD 理解 HPKE 的组成，最后练习数字签名和公钥验签。

手写练习集中在能直接看出算法为何成立的步骤，例如默克尔树如何重算根、公钥算法如何复用 A 组的模幂和曲线运算。哈希与对称密码的底层运算，以及标准加密和签名方案，使用库接口配合测试向量或失败用例学习。

#### 哈希函数与默克尔树

从 SHA-256 的字节摘要出发，用叶子和内部节点的不同前缀构造默克尔树。验证包含证明时，从同一可信树头取得根和树大小，从指定叶子按左右顺序逐层重算。再用 Poseidon 认识适合在有限域电路中计算的哈希。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| C01a 密码学哈希（SHA-256） | [C01a_sha256.rs](C_cryptography/C01a_sha256.rs) | A00 | 区分原像、第二原像和碰撞。调用 SHA-256 库接口，用 `abc` 的标准向量核对摘要，再比较一次性输入与分段输入同一串字节的结果。 |
| C01b 默克尔树哈希与包含证明 | [C01b_merkle_tree.rs](C_cryptography/C01b_merkle_tree.rs) | C01a | 复用 SHA-256 库接口，按 RFC 9162 手写树根计算、证明生成和验证。用 `0x00` 标记叶子、`0x01` 标记内部节点，以四个互异叶子手推证明，再用三个叶子核对非满树的分支规则。核对空树和单个空叶的树根，验证时根据树大小检查索引范围，并用改动叶子、索引或兄弟节点摘要的用例检查拒绝结果。 |
| C01c 有限域哈希（Poseidon） | [C01c_poseidon.rs](C_cryptography/C01c_poseidon.rs) | A03、C01a、C01b | 用 `ark-crypto-primitives` 在 `Fr` 上计算两个域元素的 Poseidon 哈希，记录所用参数集及其来源。用相同参数独立计算的参考值核对固定长度输入的输出，再交换两个输入元素观察结果。联系第 C01b 课，了解怎样用域元素作为默克尔树的节点摘要。 |

#### 消息认证与密钥派生

HMAC 用共享密钥生成和验证认证标签。HKDF 则从输入密钥材料提取伪随机密钥，再将其扩展为协议各处需要的密钥。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| C02a 消息认证（HMAC-SHA-256） | [C02a_hmac.rs](C_cryptography/C02a_hmac.rs) | C01a | 用 RFC 4231 的测试向量核对认证标签，用库接口验证完整标签，再分别改动消息、标签或密钥，并检查截短标签时的结果。 |
| C02b 密钥派生（HKDF） | [C02b_hkdf.rs](C_cryptography/C02b_hkdf.rs) | C02a | 区分 Extract、Expand、`salt` 和 `info`。用 RFC 5869 的向量核对两步的输出。固定 PRK 和 `info` 时，短输出是长输出的前缀。用不同的 `info` 为两个用途派生密钥。 |

#### 对称加密

先从 AES 的固定长度分组过渡到 CTR 模式，再用 ChaCha20 观察流密码如何生成密钥流。最后看 AEAD 怎样加密明文，并同时认证密文与关联数据。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| C03a 分组密码（AES 与 CTR 模式） | [C03a_aes_and_ctr.rs](C_cryptography/C03a_aes_and_ctr.rs) | A00 | 调用 AES-128 的单块加密接口并核对标准向量。用 CTR 的库接口加密 20 字节，再独立加密两个计数器块，逐字节核对密文，包括末段的 4 字节。同一密钥下的计数器块须保持唯一。 |
| C03b 流密码（ChaCha20） | [C03b_chacha20.rs](C_cryptography/C03b_chacha20.rs) | C03a | 用库接口和 RFC 8439 的向量核对由密钥、nonce 和计数器生成的密钥流，验证异或加解密。仅在演示中用同一组密钥、nonce 和起始计数器加密两段等长的明文，观察两段密文的异或等于两段明文的异或。 |
| C03c 认证加密（AES-GCM 与 ChaCha20-Poly1305） | [C03c_aead.rs](C_cryptography/C03c_aead.rs) | C03a、C03b | 调用两种 AEAD 的库接口做加解密往返，区分密钥、nonce、关联数据（AAD）和认证标签。关联数据保持明文并参与认证。同一密钥的每次加密使用不同的 nonce。分别改动密文、标签、AAD 或 nonce，确认解密报错。 |

#### 公钥加密与密钥协商

先用 RSA 的模幂关系理解公钥加解密，再看 Diffie–Hellman 的共享值怎样用于密钥协商和加密。到 HPKE 时，追踪接收方公钥怎样参与封装，以及收发双方怎样得到 AEAD 所需的密钥。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| C04 公钥加密（教科书 RSA 与 RSA-OAEP） | [C04_rsa_oaep.rs](C_cryptography/C04_rsa_oaep.rs) | A01、A02a、A02b、C01a | 选两个小素数计算模数和公私钥指数，复用 A01 的模幂写出教科书 RSA 的整数加解密。再用库的 RSA-OAEP 接口验证错误私钥被拒绝，并核对 SHA-256 与 2048 位模数下 190 字节可往返、191 字节被拒绝。 |
| C05a 椭圆曲线密钥协商（X25519） | [C05a_x25519.rs](C_cryptography/C05a_x25519.rs) | A10a、C02b | 复用 A10a 的 G1 点和标量乘法，写出双方各自计算共享点的步骤并核对 `a(bG) = b(aG)`。用 RFC 7748 的向量核对 X25519 共享秘密，检查全零值并派生会话密钥。应用还需核实对端公钥的来源，以确认对方身份。 |
| C05b 曲线 ElGamal 加解密 | [C05b_elgamal.rs](C_cryptography/C05b_elgamal.rs) | A10a、C05a | 复用曲线点运算，写出发送方用临时标量遮蔽消息点、接收方用私钥恢复消息点的步骤。与 `ark-crypto-primitives` 对照，再改变临时标量，检查密文不同、解密恢复的点相同。换用私钥时，观察解密返回另一个点。 |
| C05c 公钥混合加密（HPKE） | [C05c_hpke.rs](C_cryptography/C05c_hpke.rs) | C02b、C03c、C05a | 用 `hpke` 的基础模式接口解密 RFC 9180 的两条有序消息，观察乱序时的失败。再用密钥封装（KEM）、密钥派生（KDF）和 AEAD 完成往返，检查私钥、AAD、`info` 对解密的影响。 |

#### 数字签名

用签名私钥对消息签名，再用验签公钥检查消息和签名。对照 Ed25519、ECDSA 和 RSA-PSS 的公钥类型、签名编码及验签接口。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| C06a Ed25519 签名 | [C06a_ed25519.rs](C_cryptography/C06a_ed25519.rs) | A10a、C01a | 用 `ed25519-dalek` 签名和验签，按 RFC 8032 的向量核对公钥和签名。分别改动消息、签名字节或公钥，观察解析和验签各自的结果。 |
| C06b ECDSA 签名（P-256） | [C06b_ecdsa.rs](C_cryptography/C06b_ecdsa.rs) | A10a、A12、C01a | 复用 `p256` 的点和标量运算，用 RFC 6979 公开向量中的临时标量 `k` 复算签名分量 `r`、`s`。再用库接口签名和验签，对照定长编码与 DER 编码，并分别检查篡改消息和截断编码时的结果。 |
| C06c RSA-PSS 签名 | [C06c_rsa_pss.rs](C_cryptography/C06c_rsa_pss.rs) | C04 | 用库接口对同一条消息生成两份带随机盐的签名，检查签名不同且都能通过验签。分别检查改动消息、换用公钥和截短签名的验签结果，并区分签名解析和验签。 |

### Z 常用零知识证明协议

先用 Schnorr 学习知识证明的消息流程，再把平方关系写成 R1CS 电路并跑通 Groth16。KZG 和求值域工具为 PLONK 做准备，多线性扩展则引出独立的 sum-check 练习。

| 课程 | 计划文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| Z01 Schnorr 知识证明 | `Z_zero_knowledge/Z01_schnorr_proof.rs` | A10a | 用曲线点关系 `Y = xG` 学习交互式的承诺、挑战和响应。验证诚实响应，随后单独改动响应并检查拒绝结果。 |
| Z02 Fiat–Shamir 与交互记录（transcript） | `Z_zero_knowledge/Z02_fiat_shamir.rs` | A12、C01a、Z01 | 用协议标签、公开陈述和承诺的规范编码派生 Schnorr 挑战。让证明方和验证方重算同一挑战，再改动公开陈述并试验原证明的验证结果。 |
| Z03 R1CS 约束 | `Z_zero_knowledge/Z03_r1cs_constraints.rs` | A04 | 用矩阵与向量的乘法读懂 R1CS 的系数矩阵 `A`、`B`、`C`，再用 `ark-relations` 把 `x · x = y` 写成一条约束。保持 `y = 9`，分别用 `x = 3` 和 `x = 4` 检查约束是否满足。 |
| Z04 电路变量与约束组件 | `Z_zero_knowledge/Z04_r1cs_gadgets.rs` | Z03 | 用 `ark-r1cs-std` 的域变量重写第 Z03 课的电路。区分常量、公开输入和私有见证，比较两种写法的约束检查结果。 |
| Z05 Groth16 证明与验证 | `Z_zero_knowledge/Z05_groth16.rs` | A11、Z04 | 用第 Z04 课的电路完成参数生成、证明生成和验证。先用 `y = 9` 验证，再保留原证明并改用 `y = 10`，确认验证无法通过。 |
| Z06 KZG 多项式承诺 | `Z_zero_knowledge/Z06_kzg_commitment.rs` | A05a、A10b、A11 | 理解结构化参考串（SRS）与次数上界。用 `ark-poly-commit` 的 `MarlinKZG10` 变体对 `f` 作承诺，在 `z` 处开启并验证求值 `v = f(z)`，随后仅改动声称的 `v` 并检查验证结果。 |
| Z07 PLONK 算术化 | `Z_zero_knowledge/Z07_plonk_arithmetization.rs` | A05b、A07、Z03 | 将 `x² = y` 拆成乘法门 `a · b = c`、复制约束 `a = b` 和公开输入约束 `c = y`。认识选择器和置换，再用 `a = 1`、`b = c = y = 9` 检查乘法门通过而复制约束失败的情形。 |
| Z08 PLONK 证明与验证 | `Z_zero_knowledge/Z08_plonk_proof.rs` | Z02、Z05、Z06、Z07 | 对照原版 PLONK，追踪置换约束、商多项式和求值开启在证明流程中的作用。用采用 KZG 的 Rust 实现生成平方关系证明，以 `y = 9` 验证，再改成 `y = 10` 检查拒绝结果，并和 Groth16 的电路与参数接口对照。 |
| Z09 Sum-check 协议 | `Z_zero_knowledge/Z09_sum_check.rs` | A09 | 枚举 `f(a,b) = a + 2b + 3ab` 在四个布尔点的值，得到总和 `9`。模拟交互式 sum-check，检查每轮次数上界及 `g(0) + g(1)` 与当前声明的一致性，最后将末轮结果与原多项式在随机挑战点的值对照。保留首轮消息，把总和改成 `10`，检查第一轮是否拒绝。 |

继续往下可以从第 Z06 课延伸到批量开启或 IPA 多项式承诺，从第 Z09 课延伸到 GKR，观察 sum-check 如何用于分层电路的验证。第 Z02 课之后也可选做 Schnorr 签名，比较消息如何参与挑战计算。[`ark-crypto-primitives` 的 Schnorr 签名模块](https://docs.rs/crate/ark-crypto-primitives/0.5.0/source/src/signature/)

## 每课怎么学

1. 看文件顶部的前置知识、目标和预期输出，先用简单的输入手算一遍。
2. 运行示例，用手算结果、朴素实现或标准测试向量核对输出。有库对照时，跟着代码确认 trait 导入、输入类型和适用条件。
3. 做课尾的「接口练习」，先预测改变一个输入后的结果，再调用库接口验证。涉及解码、认证、约束检查或证明验证时，观察失败发生在哪一步。
4. 用断言保留关键结果。涉及验证的练习同时覆盖预期的接受和拒绝结果。

## 项目组织与实现顺序

- A、C、Z 三组分别使用 `A_algebra/`、`C_cryptography/` 和 `Z_zero_knowledge/`。同一主题的连续课程共用数字编号，以 `a`、`b`、`c` 标记顺序，例如 A05a、A05b 和 C03a、C03b、C03c。已实现的课程各有一个带 `main` 的 `.rs` 文件，并在根目录 `Cargo.toml` 中用 `[[example]]` 注册。
- A 组使用 arkworks 0.5，整数算法对照另用 `num-integer`、`num-bigint` 和 `num-prime`。从根目录执行 `cargo run --example A00_arkworks_setup` 可运行第 A00 课。运行其他示例时，用对应文件名去掉 `.rs` 作为示例名。
- 共用工具文件直接用功能命名。教学文件在模块声明旁注明实现位置。
- 第 A01、A02a、A02b 课的手写实现使用标准整数类型，并共用平方–乘法。[整数模幂实现](A_algebra/modular.rs)
- 第 A02a、A02b 课共用试除分解与素性判定。[试除分解实现](A_algebra/factorization.rs)
- 第 A04 课的高斯–约当消元也用于第 A08 课构造的有限域方程组。[有限域消元实现](A_algebra/linalg.rs)
- 第 C04 课复用第 A01 课的整数模幂，第 C05a、C05b 课复用第 A10a 课的曲线群运算。
- 第 Z03、Z04 课先独立验证约束，再接入第 Z05 课的 Groth16。第 Z08 课可用 `dusk-plonk` 作为端到端实现的候选，实施时标明库版本、曲线和参数来源。第 Z09 课可在完成第 A09 课后独立实现。

## 参考资料

- 有限域、曲线群、多项式和序列化。[arkworks Algebra](https://github.com/arkworks-rs/algebra)
- 欧几里得算法、CRT、欧拉函数与原根。[MIT 数论讲义](https://ocw.mit.edu/courses/18-781-theory-of-numbers-spring-2012/resources/lecture-notes/)
- 求值域、FFT 和消失多项式。[`ark-poly` 的 `EvaluationDomain` 文档](https://docs.rs/ark-poly/0.5.0/ark_poly/domain/trait.EvaluationDomain.html)
- Reed–Solomon 码的定义与解码。[华盛顿大学编码理论讲义](https://homes.cs.washington.edu/~anuprao/pubs/codingtheory/lecture4.pdf)
- BLS12-381 的类型与域参数。[`ark-bls12-381` 文档](https://docs.rs/ark-bls12-381/0.5.0/ark_bls12_381/)
- G1 点的规范编码与解码校验。[`CanonicalDeserialize` 文档](https://docs.rs/ark-serialize/0.5.0/ark_serialize/trait.CanonicalDeserialize.html)、[BLS12-381 G1 的序列化实现](https://docs.rs/ark-bls12-381/0.5.0/src/ark_bls12_381/curves/g1.rs.html#91-140)
- 哈希、默克尔树与有限域哈希。[SHA 测试向量（RFC 6234 §8.5）](https://www.rfc-editor.org/rfc/rfc6234.html#section-8.5)、[默克尔树哈希及包含证明（RFC 9162 §2.1）](https://www.rfc-editor.org/rfc/rfc9162.html#section-2.1)、[Poseidon 论文](https://www.usenix.org/conference/usenixsecurity21/presentation/grassi)、[`ark-crypto-primitives` 0.5.1 Poseidon 实现](https://github.com/arkworks-rs/crypto-primitives/blob/3e85e65f38df14feee1c53310c3966d1063edd43/crypto-primitives/src/crh/poseidon/mod.rs)
- 消息认证与密钥派生。[HMAC-SHA-256 向量（RFC 4231）](https://www.rfc-editor.org/rfc/rfc4231.html#section-4)、[HKDF 规范与向量（RFC 5869）](https://www.rfc-editor.org/rfc/rfc5869.html)
- 对称加密与认证加密。[AES 标准（FIPS 197）](https://csrc.nist.gov/pubs/fips/197/final)、[CTR 模式（NIST SP 800-38A）](https://csrc.nist.gov/pubs/sp/800/38/a/final)、[GCM 模式（NIST SP 800-38D）](https://csrc.nist.gov/pubs/sp/800/38/d/final)、[ChaCha20 与 Poly1305（RFC 8439）](https://www.rfc-editor.org/rfc/rfc8439.html)
- 公钥加密与密钥协商。[PKCS #1 v2.2（RFC 8017）](https://www.rfc-editor.org/rfc/rfc8017.html)、[X25519 密钥协商及向量（RFC 7748 §6.1）](https://www.rfc-editor.org/rfc/rfc7748.html#section-6.1)、[`ark-crypto-primitives` 0.5.1 ElGamal 实现](https://github.com/arkworks-rs/crypto-primitives/blob/3e85e65f38df14feee1c53310c3966d1063edd43/crypto-primitives/src/encryption/elgamal/mod.rs)、[HPKE 规范（RFC 9180）](https://www.rfc-editor.org/rfc/rfc9180.html)
- 公钥签名标准与 Rust 接口。[Ed25519 向量（RFC 8032 §7.1）](https://www.rfc-editor.org/rfc/rfc8032.html#section-7.1)、[P-256 签名向量（RFC 6979 §A.2.5）](https://www.rfc-editor.org/rfc/rfc6979.html#appendix-A.2.5)、[数字签名标准（FIPS 186-5）](https://csrc.nist.gov/pubs/fips/186-5/final)、[RustCrypto](https://github.com/RustCrypto)、[`ed25519-dalek` 2.2.0 文档](https://docs.rs/ed25519-dalek/2.2.0/ed25519_dalek/)、[`p256` 0.13.2 文档](https://docs.rs/p256/0.13.2/p256/)
- 约束系统与电路组件。[`ark-relations` 的 R1CS 文档](https://docs.rs/ark-relations/0.5.1/ark_relations/r1cs/)、[`ark-r1cs-std` 文档](https://docs.rs/ark-r1cs-std/0.5.0/ark_r1cs_std/)
- Groth16 与 KZG 的 Rust 实现。[arkworks Groth16](https://github.com/arkworks-rs/groth16)、[`ark-poly-commit` 接口与示例](https://docs.rs/ark-poly-commit/latest/ark_poly_commit/)
- PLONK 的算术化、置换论证及 Rust 实现。[PLONK 论文](https://eprint.iacr.org/2019/953)、[Dusk PLONK](https://github.com/dusk-network/plonk)
- 多线性扩展、sum-check、Fiat–Shamir 和 GKR。[Justin Thaler《Proofs, Arguments, and Zero-Knowledge》](https://people.cs.georgetown.edu/jthaler/ProofsArgsAndZK.html)、[arkworks Sumcheck](https://github.com/arkworks-rs/sumcheck)
