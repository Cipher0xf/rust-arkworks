# arkworks 课程导览

这组课程接在 `rust_basics` 之后。先学习整数数论、有限域上的矩阵与多项式，以及曲线群，再用 Rust 库练习加解密与签名，最后用这些工具理解零知识证明。可从 [Rust 基础课程导览](../rust_basics/rust_course_guide.md) 跳转到示例，或用 [Rust 基础笔记](../rust_basics/rust_notes.pdf) 复习泛型、trait、`Result` 和测试。

贯穿 A 组和 Z 组的练习是 `x² = y`。先在 BLS12-381 的标量域 `Fr` 中用 `x = 3` 算出 `y = 9`，再把 `x` 作为私有见证、`y` 作为公开输入，分别用 R1CS 和 PLONK 的门来表达这个关系。

## 课程索引

[基础与代数工具](#a-基础与代数工具) · [常用密码学算法](#c-常用密码学算法) · [零知识证明](#z-常用零知识证明协议) · [共享实现](#共享实现) · [参考资料](#参考资料)

在仓库根目录用 `cargo run -- A05b` 看课前问题，用 `cargo run --example A05b_interpolation_and_vanishing` 运行。表中列出直接前置课，连续的 a、b、c 表示同一主题的不同步骤。

### A 基础与代数工具

[代数 API 速查](algebra_api_notes.pdf)按课号给出导入、调用和边界条件。读代码时先确定对象，再判断能做什么运算。

| 先分清 | 如何核对 | 对应课程 |
| --- | --- | --- |
| 整数、域元素 | 同样写成 3，整数和 `Fr` 调用的方法与除法规则不同 | A01、A03 |
| 正向计算、逆向求解 | 已知 `x` 求 `Ax` 只有一个结果。给定 `b` 求 `Ax=b` 时可能无解或多解 | A04a、A04b |
| 系数、求值 | `[1, 2, 1]` 按系数解释是 `(1+t)²`。按求值解释还要知道取样点和顺序 | A05a、A05b、A07a |
| 擦除、错误 | 擦除时知道哪个位置缺失。纠错时还要确定哪个位置不可信 | A08a、A08b |
| 标量、坐标、编码 | G1 标量属于 `Fr`，仿射坐标属于 `Fq`，序列化后得到字节 | A10a、A12 |

#### 第一单元　整数与数论

跑通 Cargo 示例后，从整数同余学起。用扩展欧几里得算法求模逆，用试除和模幂理解素性检验与乘法阶，最后找出供 A07a 使用的四阶单位根。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| A00 项目入门 | [A00_arkworks_setup.rs](A_algebra/A00_arkworks_setup.rs) | Rust 基础 | 认识 `ark-ff` 和曲线实现 crate，用 BLS12-381 的标量域 `Fr` 做一次加法，跑通第一个 Cargo 示例。 |
| A01 整数模运算与 CRT | [A01_integer_modular_arithmetic.rs](A_algebra/A01_integer_modular_arithmetic.rs) | A00、Rust 基础 | 手写 GCD、带溢出检查的 LCM、扩展 GCD 和平方–乘法。核对 Bézout 等式、复合模数下的逆元，以及中国剩余定理合并同余式的结果。 |
| A02a 素性检验与因数分解 | [A02a_primality_and_factorization.rs](A_algebra/A02a_primality_and_factorization.rs) | A01 | 用试除分解整数并判断素性。以 `561` 比较费马检验与 Miller–Rabin，再用 `2047` 观察合数也可能通过单轮检验。 |
| A02b 欧拉函数、乘法阶与原根 | [A02b_totient_and_primitive_roots.rs](A_algebra/A02b_totient_and_primitive_roots.rs) | A01、A02a | 从素因子计算 `φ(n)`，分解 `p−1` 并用模幂求乘法阶、判别原根，再构造本原单位根。 |

#### 第二单元　有限域与线性代数

从一个域元素的逆元出发，先给定矩阵和向量计算乘积，再固定矩阵和乘积反求向量。消元时，为什么必须先找到非零主元？

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| A03 有限域 | [A03_finite_fields.rs](A_algebra/A03_finite_fields.rs) | A00、A01 | 学习模运算、乘法逆元和 `Field` trait。算出 `3² = 9`，检查非零元素与其逆元相乘得到 `1`，再观察 `0` 求逆的结果。 |
| A04a 有限域向量与矩阵 | [A04a_field_matrices.rs](A_algebra/A04a_field_matrices.rs) | A03 | 用手写点积和 `Fr::sum_of_products` 核对 `Ax = [5, 23]`。再计算一个 2×3 矩阵与三维向量的乘积，观察输入、输出长度。 |
| A04b 线性方程组与高斯–约当消元 | [A04b_linear_systems.rs](A_algebra/A04b_linear_systems.rs) | A04a | 固定上节课的 `A` 和 `b`，反求 `x`。通过换行和主元理解秩，区分唯一解、多解和无解，核对特解 `Ax₀ = b` 与零空间基向量 `Av = 0`。 |

#### 第三单元　多项式与编码

先在系数和求值之间转换，再看带余除法如何用于求公因子和构造扩域。学习 NTT 和 RS 码时，留意两者对求值点的要求。前者利用单位根的结构，后者只需取样点互异即可编码。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| A05a 一元多项式 | [A05a_univariate_polynomials.rs](A_algebra/A05a_univariate_polynomials.rs) | A03 | 用 `ark-poly` 表示有限域上的一元多项式，区分系数和求值结果。把 `t² + 2t + 1` 在 `t = 3` 处的库函数结果与手算结果 `16` 对照。 |
| A05b 插值与消失多项式 | [A05b_interpolation_and_vanishing.rs](A_algebra/A05b_interpolation_and_vanishing.rs) | A05a | 用 `n` 个互异点的求值插出次数小于 `n` 的唯一多项式。构造点集 `H` 的消失多项式 `Z_H`，通过带余除法检查某个多项式是否在 `H` 上处处为零。 |
| A06a 多项式欧几里得算法 | [A06a_polynomial_gcd.rs](A_algebra/A06a_polynomial_gcd.rs) | A01、A05b | 用带余除法迭代求 GCD，将非零结果化为首一多项式。改变输入的常数倍，检查公共因子和零多项式边界。 |
| A06b 二次扩域 | [A06b_quadratic_extensions.rs](A_algebra/A06b_quadratic_extensions.rs) | A06a | 检查 `u² + 1` 在 `F₇` 上的不可约性，用 `u² = −1` 化简乘积，用共轭求逆。与 `Fp2` 对照后，再计算 BLS12-381 的 `Fq2` 乘积。 |
| A07a 求值域与数论变换（NTT） | [A07a_ntt.rs](A_algebra/A07a_ntt.rs) | A02b、A05b | 在 `F₁₇` 中用四阶单位根构造求值域，手写基 2 蝶形与逆变换，对照 `fft`、`ifft` 核对求值顺序和恢复的系数。 |
| A07b 快速多项式乘法与循环卷积 | [A07b_convolution.rs](A_algebra/A07b_convolution.rs) | A07a | 用同一对多项式比较八点和四点变换。用朴素乘法核对完整乘积，再用模 `t⁴ − 1` 的余式解释高次项回绕。 |
| A08a RS 编码与擦除恢复 | [A08a_reed_solomon_encoding.rs](A_algebra/A08a_reed_solomon_encoding.rs) | A04a、A05b | 用多项式求值和 Vandermonde 矩阵核对 Reed–Solomon 码 RS(5, 3) 的码字。擦除两个已知位置后插值恢复，再检查只剩两个符号时的结果。 |
| A08b RS 错误定位与纠正 | [A08b_reed_solomon_decoding.rs](A_algebra/A08b_reed_solomon_decoding.rs) | A04b、A08a | 接收五个符号但不知道错误位置。用 Welch–Berlekamp 算法求解错误定位多项式，重新编码核对差异，比较零处、一处和两处错误。 |

#### 第四单元　多线性多项式

把一元插值推广到多个变量。逐个固定变量，观察四个布尔点上的值如何确定整个多线性扩展，为 Z13 的求和验证做准备。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| A09 多线性扩展（MLE） | [A09_multilinear_extension.rs](A_algebra/A09_multilinear_extension.rs) | A05a、A05b | 把二变量函数的四个布尔点值写成求值表，用 `ark-poly` 构造多线性扩展。检查四个布尔点和一个非布尔点的求值。 |

#### 第五单元　椭圆曲线与配对

第 A10a 课讲曲线上的点加法和标量乘法，第 A10b 课将多组标量和点合起来做 MSM。准备学习配对时，可以回看第 A06b 课的二次扩域，理解 G2 的坐标域。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| A10a 椭圆曲线群 | [A10a_elliptic_curves.rs](A_algebra/A10a_elliptic_curves.rs) | A03 | 区分 G1 的坐标域 `Fq` 和标量域 `Fr`，认识仿射与射影表示。取生成元 `G`，验证 `G + G` 与 `2 · G` 表示同一个点。 |
| A10b 多标量乘法（MSM） | [A10b_msm.rs](A_algebra/A10b_msm.rs) | A10a | 用 `ark-ec` 计算多个标量与曲线点的乘积之和，与逐项标量乘法后相加的结果对照。再用带长度检查的接口验证点数和标量数不一致时会报错。 |
| A11 双线性配对 | [A11_pairing.rs](A_algebra/A11_pairing.rs) | A10a | 认识 BLS12-381 的 `G1`、`G2` 和目标群 `GT`。取 G1 点 `P`、G2 点 `Q` 和标量 `a`，验证 `e(aP, Q) = e(P, aQ)`。 |

#### 第六单元　数学对象的字节表示

将域元素和曲线点写成字节，再读回原对象。留意编码格式和输入边界，这两项会影响后续协议中双方能否得到相同的交互记录。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| A12 规范序列化 | [A12_canonical_serialization.rs](A_algebra/A12_canonical_serialization.rs) | A03、A10a | 用 `ark-serialize` 将域元素和 G1 点编码为字节，再用匹配的格式解码。比较点的压缩与未压缩编码，对比截断时解码失败和多一个字节时解码成功但有剩余输入。 |

### C 常用密码学算法

[密码学 API 速查](cryptography_api_notes.pdf)给出每课的最小调用、输入条件和接口练习。阅读时把输入分为公开参数、秘密材料和收到的字节。先看谁掌握哪些值，再问调用成功说明了什么。

| 观察到的结果 | 还要核对什么 | 对应课程 |
| --- | --- | --- |
| 消息摘要相同 | 比较的基准从哪里来？能否用共享密钥验证消息？ | C01a、C02a |
| 对称解密返回字节 | 接口有没有检查认证标签？只改关联数据会怎样？ | C03a～C03c |
| 双方算出相同的密钥 | 公钥顺序和派生上下文是否一致？对端公钥来源是否可信？ | C02b、C05a、C05c |
| 签名字节能解析 | 用指定公钥对原始消息验签是否通过？ | C06a～C06c |

示例里的固定密钥、nonce、测试标量和公开向量用于复现结果。对照实验只改变一项输入。阅读手写算法时留意数学关系，阅读库调用时留意参数、返回类型与错误分支。

#### 第一单元　哈希函数与默克尔树

从 SHA-256 的字节摘要出发，用叶子和内部节点的不同前缀构造默克尔树。验证包含证明时，从同一可信树头取得根和树大小，从指定叶子按左右顺序逐层重算。再用 Poseidon 认识适合在有限域电路中计算的哈希。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| C01a 密码学哈希（SHA-256） | [C01a_sha256.rs](C_cryptography/C01a_sha256.rs) | A00 | 区分原像、第二原像和碰撞。调用 SHA-256 库接口，用 `abc` 的标准向量核对摘要，再比较一次性输入与分段输入同一串字节的结果。 |
| C01b 默克尔树哈希与包含证明 | [C01b_merkle_tree.rs](C_cryptography/C01b_merkle_tree.rs) | C01a | 复用 SHA-256 库接口，按 RFC 9162 手写树根计算、证明生成和验证。用 `0x00` 标记叶子、`0x01` 标记内部节点，以四个互异叶子手推证明，再用三个叶子核对非满树的分支规则。核对空树和单个空叶的树根，验证时根据树大小检查索引范围，并用改动叶子、索引或兄弟节点摘要的用例检查拒绝结果。 |
| C01c 有限域哈希（Poseidon） | [C01c_poseidon.rs](C_cryptography/C01c_poseidon.rs) | A03、C01a、C01b | 用 `ark-crypto-primitives` 在 `Fr` 上计算两个域元素的 Poseidon 哈希，记录所用参数集及其来源。用相同参数独立计算的参考值核对固定长度输入的输出，再交换两个输入元素观察结果。联系第 C01b 课，了解怎样用域元素作为默克尔树的节点摘要。 |

#### 第二单元　消息认证与密钥派生

HMAC 用共享密钥生成和验证认证标签。HKDF 则从输入密钥材料提取伪随机密钥，再将其扩展为协议各处需要的密钥。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| C02a 消息认证（HMAC-SHA-256） | [C02a_hmac.rs](C_cryptography/C02a_hmac.rs) | C01a | 用 RFC 4231 的测试向量核对认证标签，用库接口验证完整标签，再分别改动消息、标签或密钥，并检查截短标签时的结果。 |
| C02b 密钥派生（HKDF） | [C02b_hkdf.rs](C_cryptography/C02b_hkdf.rs) | C02a | 区分 Extract、Expand、`salt` 和 `info`。用 RFC 5869 的向量核对两步的输出。固定 PRK 和 `info` 时，短输出是长输出的前缀。用不同的 `info` 为两个用途派生密钥。 |

#### 第三单元　对称加密

先从 AES 的固定长度分组过渡到 CTR 模式，再用 ChaCha20 观察流密码如何生成密钥流。最后看 AEAD 怎样加密明文，并同时认证密文与关联数据。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| C03a 分组密码（AES 与 CTR 模式） | [C03a_aes_and_ctr.rs](C_cryptography/C03a_aes_and_ctr.rs) | A00 | 调用 AES-128 的单块加密接口并核对标准向量。用 CTR 的库接口加密 20 字节，再独立加密两个计数器块，逐字节核对密文，包括末段的 4 字节。同一密钥下的计数器块须保持唯一。 |
| C03b 流密码（ChaCha20） | [C03b_chacha20.rs](C_cryptography/C03b_chacha20.rs) | C03a | 用库接口和 RFC 8439 的向量核对由密钥、nonce 和计数器生成的密钥流，验证异或加解密。仅在演示中用同一组密钥、nonce 和起始计数器加密两段等长的明文，观察两段密文的异或等于两段明文的异或。 |
| C03c 认证加密（AES-GCM 与 ChaCha20-Poly1305） | [C03c_aead.rs](C_cryptography/C03c_aead.rs) | C03a、C03b | 调用两种 AEAD 的库接口做加解密往返，区分密钥、nonce、关联数据（AAD）和认证标签。关联数据保持明文并参与认证。同一密钥的每次加密使用不同的 nonce。分别改动密文、标签、AAD 或 nonce，确认解密报错。 |

#### 第四单元　公钥加密与密钥协商

先用 RSA 的模幂关系理解公钥加解密，再看 Diffie–Hellman 的共享值怎样用于密钥协商和加密。到 HPKE 时，追踪接收方公钥怎样参与封装，以及收发双方怎样得到 AEAD 所需的密钥。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| C04 公钥加密（教科书 RSA 与 RSA-OAEP） | [C04_rsa_oaep.rs](C_cryptography/C04_rsa_oaep.rs) | A01、A02a、A02b、C01a | 选两个小素数计算模数和公私钥指数，复用 A01 的模幂写出教科书 RSA 的整数加解密。再用库的 RSA-OAEP 接口验证错误私钥被拒绝，并核对 SHA-256 与 2048 位模数下 190 字节可往返、191 字节被拒绝。 |
| C05a 椭圆曲线密钥协商（X25519） | [C05a_x25519.rs](C_cryptography/C05a_x25519.rs) | A10a、C02b | 复用 A10a 的 G1 点和标量乘法，写出双方各自计算共享点的步骤并核对 `a(bG) = b(aG)`。用 RFC 7748 的向量核对 X25519 共享秘密，检查全零值并派生会话密钥。应用还需核实对端公钥的来源，以确认对方身份。 |
| C05b 曲线 ElGamal 加解密 | [C05b_elgamal.rs](C_cryptography/C05b_elgamal.rs) | A10a、C05a | 复用曲线点运算，写出发送方用临时标量遮蔽消息点、接收方用私钥恢复消息点的步骤。与 `ark-crypto-primitives` 对照，再改变临时标量，检查密文不同、解密恢复的点相同。换用私钥时，观察解密返回另一个点。 |
| C05c 公钥混合加密（HPKE） | [C05c_hpke.rs](C_cryptography/C05c_hpke.rs) | C02b、C03c、C05a | 用 `hpke` 的基础模式接口解密 RFC 9180 的两条有序消息，观察乱序时的失败。再用密钥封装（KEM）、密钥派生（KDF）和 AEAD 完成往返，检查私钥、AAD、`info` 对解密的影响。 |

#### 第五单元　数字签名

用签名私钥对消息签名，再用验签公钥检查消息和签名。对照 Ed25519、ECDSA 和 RSA-PSS 的公钥类型、签名编码及验签接口。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| C06a Ed25519 签名 | [C06a_ed25519.rs](C_cryptography/C06a_ed25519.rs) | A10a、C01a | 用 `ed25519-dalek` 签名和验签，按 RFC 8032 的向量核对公钥和签名。分别改动消息、签名字节或公钥，观察解析和验签各自的结果。 |
| C06b ECDSA 签名（P-256） | [C06b_ecdsa.rs](C_cryptography/C06b_ecdsa.rs) | A10a、A12、C01a | 复用 `p256` 的点和标量运算，用 RFC 6979 公开向量中的临时标量 `k` 复算签名分量 `r`、`s`。再用库接口签名和验签，对照定长编码与 DER 编码，并分别检查篡改消息和截断编码时的结果。 |
| C06c RSA-PSS 签名 | [C06c_rsa_pss.rs](C_cryptography/C06c_rsa_pss.rs) | C04 | 用库接口对同一条消息生成两份带随机盐的签名，检查签名不同且都能通过验签。分别检查改动消息、换用公钥和截短签名的验签结果，并区分签名解析和验签。 |

### Z 常用零知识证明协议

**五个单元共 14 课（Z00～Z13），均可独立运行。** 在仓库根目录用 `cargo run -- z` 列出全部课号和命令。先用 `cargo run -- Z06` 阅读思考题，再用 `cargo run --example Z06_r1cs_constraints` 核对。

#### 第一单元　公开陈述、随机性与承诺

从 A03 的平方关系出发。先区分“知道一个满足关系的值”和“把这个值交给别人检查”，再学习如何先固定消息、稍后公开消息。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| Z00 公开输入与私有见证 | [Z00_statement_and_witness.rs](Z_zero_knowledge/Z00_statement_and_witness.rs) | A03 | 固定 `y = 9`，分别检查 `3`、`−3` 和 `4`。再固定见证改动公开输入。区分一个见证无效和一个陈述为假。 |
| Z01 随机标量 | [Z01_random_scalars.rs](Z_zero_knowledge/Z01_random_scalars.rs) | A03、Z00 | 用公开种子重放 `StdRng` 的输出。改用 `OsRng` 后验证非零标量的逆元性质，说明何时需要排除零。 |
| Z02 承诺与打开 | [Z02_commitment_opening.rs](Z_zero_knowledge/Z02_commitment_opening.rs) | C01a、Z01 | 对固定标签、8 字节消息和 32 字节随机盐求 SHA-256。先核对固定向量，再用新盐做承诺，分别修改消息和盐。 |
| Z03 Pedersen 承诺 | [Z03_pedersen_commitment.rs](Z_zero_knowledge/Z03_pedersen_commitment.rs) | A10a、Z02 | 用哈希到曲线导出第二个生成元 `H`。比较同一消息的两份 `C = mG + rH`，再用消息之和、盲因子之和打开相加后的承诺。 |

**复习**　Z02 与 Z03 的接收方在打开时都会看到消息。隐藏性关心打开之前能否区分消息，绑定性关心同一承诺能否被打开成不同消息。即使两份承诺都能正确打开，也还没有证明其中的消息满足某个计算关系。

#### 第二单元　从交互式知识证明到非交互式证明

改用曲线点关系 `Y = xG`。证明者持有标量 `x`，验证者知道点 `Y`。两课共用 [Schnorr 运算](shared/schnorr.rs)。先手算 `x = 3`、`k = 5`、`c = 7` 时的响应，再跟踪随机交互。公开的小整数仅用于核对公式。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| Z04 Schnorr 知识证明 | [Z04_schnorr_proof.rs](Z_zero_knowledge/Z04_schnorr_proof.rs) | A10a、Z03 | 按顺序发送 `R`、`c`、`s`。将响应加 1 检查拒绝，再把顺序反过来，观察模拟器怎样由 `c` 和 `s` 计算 `R`。 |
| Z05 Fiat–Shamir 与交互记录（transcript） | [Z05_fiat_shamir.rs](Z_zero_knowledge/Z05_fiat_shamir.rs) | A12、C01a、Z04 | 用约定的字节编码和 SHA-512 派生标量挑战。验证者只接收证明 `(R, s)`，结合公开信息重算挑战。分别改动公开点、上下文和响应。 |

| 步骤 | Z04 交互式 | Z05 非交互式 |
| --- | --- | --- |
| 首条消息 | 证明者抽取新鲜的非零标量 `k`，发送 `R = kG` | 证明者先计算 `R`，暂不发送 |
| 挑战 | 验证者收到 `R` 后独立采样 `c` | 双方按同一规则从公开记录计算 `c` |
| 响应 | 证明者发送 `s = k + cx` | 证明者发送 `(R, s)` |
| 验证 | 用先前发出的挑战检查 `sG = R + cY` | 用重算的挑战检查同一等式 |

Z05 的哈希输入依次为固定协议标签、上下文长度（8 字节大端）、上下文字节、`G`、`Y` 和 `R`。三个点各使用 48 字节的规范压缩编码。摘要按大端整数解释后对标量域的模数取余。响应在挑战之后才生成，不进入这次哈希。这里采用教学用编码和加号形式的响应，阅读 RFC 8235 时注意其响应使用减号，验证等式也随之调整。

**复习**　为什么事后拿到一份满足等式的三元组，与亲自按顺序参与交互有区别？Z04 的模拟器可以先选挑战。到了 Z05，改变 `R` 也会改变派生挑战所用的记录。

#### 第三单元　从平方关系到 Groth16

回到 Z00 的 `x² = y`。先把赋值向量写成 `z = [1, y, x]`，再看 [手写约束](shared/square_constraint.rs) 与 [组件电路](shared/square_circuit.rs) 如何用同一组系数取出 `x` 和 `y`。到 Z08 时，验证者只拿到验证密钥、公开输入 `y` 和证明。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| Z06 R1CS 约束 | [Z06_r1cs_constraints.rs](Z_zero_knowledge/Z06_r1cs_constraints.rs) | A04a、Z00 | 手算一条约束中的三个点积，用 `ark-relations` 写入约束并核对稀疏矩阵。固定 `y = 9`，检查 `3`、`−3` 和 `4`，定位失败的约束。 |
| Z07 电路变量与约束组件 | [Z07_r1cs_gadgets.rs](Z_zero_knowledge/Z07_r1cs_gadgets.rs) | Z06 | 区分常量、公开输入和私有见证。用 `FpVar` 的 `square_equals` 写出同一条约束，对照手写矩阵和检查结果。 |
| Z08 Groth16 证明与验证 | [Z08_groth16.rs](Z_zero_knowledge/Z08_groth16.rs) | A11、Z07 | 生成参数，为 `y = 9` 生成并验证证明。分别试验把 `y` 改成 `10` 和漏传 `y`。最后复用参数，对比新旧证明在 `y = 16` 时的验证结果。 |

**读懂一行约束**　R1CS（秩一约束系统）要求每一行都满足 `(Aᵢ · z) × (Bᵢ · z) = Cᵢ · z`。本例只有一行。左边的两个因子都选取第 2 列，右边选取第 1 列，列号从 0 开始。

| 系数行 | 按 `[1, y, x]` 排列的系数 | 稀疏表示（系数，列号） | 代入 `z = [1, 9, 4]` |
| --- | --- | --- | --- |
| A、B 各一行 | `[0, 0, 1]` | `[(1, 2)]` | 各得到 `4` |
| C 的一行 | `[0, 1, 0]` | `[(1, 1)]` | 得到 `9` |

因此 `4 × 4 ≠ 9`，这组赋值检查失败。换成 `x = 3`，只需改变赋值，三行系数都保持不变。Z07 在 `Setup` 模式下留空赋值，仍能得到相同的矩阵。Z08 由这套电路生成参数，证明时才填入 `y` 和 `x`。单机生成参数只用于演示，实际部署需要为电路安排可信设置并确保设置中的秘密随机量不被保留。

**复习**　为什么实例有两列，验证时却只传 `[y]`？常数 `1` 由库处理。传入 `[10]` 时，原证明验证得到 `Ok(false)`，传入 `[]` 则因输入数量不符得到 `Err`。再看 `y = 16`，明明有见证 `4`，为什么要重新生成证明？

回想 Z00 的 `y.sqrt()` 练习。即使验证接口不接收见证，任何人仍能从 `9` 求出平方根。这个例子适合观察证明流程，公开输入本身能透露多少信息也值得单独分析。

#### 第四单元　多项式承诺与 PLONK

先回答一个问题。验证者手中只有对 `f` 的承诺，怎样检查 `f(3) = 16`？再回到平方关系，把门和接线写成多项式关系，观察 PLONK 怎样使用求值证明。

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| Z09 多项式承诺入门 | [Z09_polynomial_commitment.rs](Z_zero_knowledge/Z09_polynomial_commitment.rs) | A05b、Z02 | 对 `f(t) = t² + 2t + 1` 做带余除法。固定 `z = 3`，比较 `v = 16` 与 `v = 17` 的商和余式，再尝试用商恢复原多项式。 |
| Z10 KZG 多项式承诺 | [Z10_kzg_commitment.rs](Z_zero_knowledge/Z10_kzg_commitment.rs) | A10b、A11、Z09 | 用 `ark-poly-commit` 的 `MarlinKZG10` 生成承诺和开启证明。用多标量乘法核对承诺，用基础 KZG 配对等式核对两次验证结果。 |
| Z11 PLONK 算术化 | [Z11_plonk_arithmetization.rs](Z_zero_knowledge/Z11_plonk_arithmetization.rs) | A07a、Z06 | 用两行门表达平方关系，插值后检查门多项式能否被 `t² − 1` 整除。试验两个乘数不同和跨行替换乘积，观察复制检查。 |
| Z12 PLONK 证明与验证 | [Z12_plonk_proof.rs](Z_zero_knowledge/Z12_plonk_proof.rs) | Z05、Z08、Z10、Z11 | 用 `dusk-plonk` 编译电路并生成证明。为 `y = 9` 验证通过后，保留证明，只将公开输入改为 `10`。 |

**从商到开启证明**　Z09 中 `f(t) − 16 = (t − 3)(t + 5)`。把商的系数直接交给验证者，他就能反推出 `f`。基础 KZG 借助结构化参考串（SRS），让双方使用与秘密标量 `τ` 有关的群元素。

1. 证明者用 `G、τG、τ²G` 和系数 `[1, 2, 1]` 计算承诺 `C = f(τ)G`，再用商的系数 `[5, 1]` 计算开启证明 `W = q(τ)G`。
2. 验证者有第二个群中的 `H、τH`，可以检查 `e(C − vG, H) = e(W, τH − zH)`。把 Z09 的恒等式代入 `t = τ`，用 A11 的双线性解释这个等式。
3. Z10 的 SRS 支持到 4 次，本次裁剪的承诺密钥支持到 2 次。示例未启用隐藏或额外的严格次数证明。Marlin 接口会从公开记录派生组合系数，所以示例比较的是两种方法的验证结果。

**从电路到 PLONK 证明**　Z11 的第一行检查 `a₀ · b₀ = c₀`，第二行检查 `a₁ = y`。还要用置换连接 `a₀ ↔ b₀` 和 `c₀ ↔ a₁`。例如两行分别填 `[1, 9, 9]` 和 `[9, 0, 0]`，两行门都通过，但第一对位置的值不同。

对照 [原版 PLONK](https://eprint.iacr.org/2019/953) 阅读 Z12。Dusk 的实现增加了第四列导线和其他门，示例只用其中的算术门。下面列出两者共同的主要步骤。

| 阶段 | 证明者的工作 | 验证者要核对的关系 |
| --- | --- | --- |
| 导线与置换 | 承诺导线多项式，用挑战压缩位置与取值，再承诺置换的累积乘积多项式 | 对应位置是否遵守复制要求，累积乘积是否满足递推和边界条件 |
| 商多项式 | 用挑战组合门、置换和边界约束，除以求值域的消失多项式，分块承诺商 | 在挑战点检查组合关系与商乘以消失多项式是否一致 |
| 求值开启 | 在挑战点 `ζ` 和移位点 `ωζ` 生成聚合开启证明，`ω` 是求值域的生成元 | 按交互记录重算挑战，检查求值与先前的承诺是否一致 |

**对照 Z08 和 Z12**　两课都在 BLS12-381 上运行，参数均由本机使用 `OsRng` 临时生成，仅用于教学。两套库各用自己的标量类型、参数和证明格式。

| 问题 | Z08 · Groth16 | Z12 · PLONK |
| --- | --- | --- |
| 怎样表达自乘 | `ark-groth16 0.5.0` 使用 R1CS 电路中的 `x.square_equals(&y)` | `dusk-plonk 0.22.1` 将同一见证接到乘法门的两个输入，再将输出接到公开输入门 |
| 何时指定电路 | 参数生成时提供空赋值电路 | 先按容量生成通用 KZG 参数，调用 `Compiler::compile` 时指定电路和交互记录标签 |
| 只把 `y` 改成 `10` | `Ok(false)` | `Err(Error::ProofVerificationError)` |

**复习**　如果为两个乘数各分配一个独立的见证，再给它们都填入 `3`，这个样例仍会通过。Z11 中哪组赋值能揭示这样的电路少了什么约束？

#### 第五单元　多线性扩展与求和验证

回到 A09 的 `f(a, b) = a + 2b + 3ab`。按 `(0, 0)、(1, 0)、(0, 1)、(1, 1)` 排列，求值是 `[0, 1, 2, 6]`。证明者声称总和为 `9`。验证者能在任意给定点计算一次 `f`，怎样利用这个能力核对总和？

| 课程 | 示例文件 | 前置课 | 学习重点与随堂验证 |
| --- | --- | --- | --- |
| Z13 Sum-check 协议 | [Z13_sum_check.rs](Z_zero_knowledge/Z13_sum_check.rs) | A09、Z01 | 先用固定挑战重放手算，再模拟两轮随机交互。分别尝试错误总和、次数超限和端点和正确的伪造末轮消息。 |

**手算两轮**　每轮先检查收到的多项式次数至多为 1，且 `g(0) + g(1)` 等于当前声明。检查通过后，验证者才独立采样挑战 `r`，将声明更新为 `g(r)`。下表固定挑战便于复算。

| 当前声明 | 证明者发送的多项式 | 验证端点和 | 挑战与新声明 |
| --- | --- | --- | --- |
| 四个布尔点上的总和为 `9` | `g₁(t) = f(t, 0) + f(t, 1) = 2 + 5t` | `2 + 7 = 9` | 取 `r_a = 2`，得到 `g₁(2) = 12` |
| 固定 `a = 2` 后总和为 `12` | `g₂(t) = f(2, t) = 2 + 8t` | `2 + 10 = 12` | 取 `r_b = 3`，得到 `g₂(3) = 26` |

最后独立计算 `f(2, 3) = 26`。把第二轮消息换成常数 `6`，次数和端点和仍然合格，最终核对却会失败。若真实交互提前公布挑战，证明者就可能针对该点构造消息。基础 sum-check 会公开逐轮多项式，本身不保证零知识。

**复习**　给第一轮消息加上 `t(t − 1)` 为什么会保留端点和？两个不同的一次多项式最多能在多少个点上取值相同？如果去掉次数限制，这个结论还能用吗？

继续往下可以从第 Z10 课延伸到批量开启或 IPA 多项式承诺，从第 Z13 课延伸到 GKR，观察 sum-check 如何用于分层电路的验证。第 Z05 课之后也可选做 Schnorr 签名，比较消息如何参与挑战计算。[`ark-crypto-primitives` 的 Schnorr 签名模块](https://docs.rs/crate/ark-crypto-primitives/0.5.0/source/src/signature/)

## 每课怎么学

1. 看文件顶部的前置知识、目标和预期输出，先用简单的输入手算一遍。
2. 运行示例，用手算结果、朴素实现或标准测试向量核对输出。有库对照时，跟着代码确认 trait 导入、输入类型和适用条件。
3. 做课尾的「接口练习」，先预测改变一个输入后的结果，再调用库接口验证。涉及解码、认证、约束检查或证明验证时，观察失败发生在哪一步。
4. 用断言保留关键结果。涉及验证的练习同时覆盖预期的接受和拒绝结果。

## 共享实现

每课都是单独的示例。文件顶部的 `#[path]` 指明共用实现的位置，按需打开即可。

| 实现 | 在哪几课使用 | 阅读重点 |
| --- | --- | --- |
| [modular.rs](shared/modular.rs) | A01、A02a、A02b、C04 | 平方与乘法、模数为零和中间乘积的位宽 |
| [factorization.rs](shared/factorization.rs) | A02a、A02b | 试除、素因子与重数 |
| [f17.rs](shared/f17.rs) | A02b、A07a、A07b | 将模数 17 和原根 3 写入小素域配置 |
| [linear_system.rs](shared/linear_system.rs) | A04b、A08b | 选主元、消元、构造特解与零空间基 |
| [reed_solomon.rs](shared/reed_solomon.rs) | A08a、A08b | 在同一组取样点上编码与重新编码 |
| [display.rs](shared/display.rs) · [hex.rs](shared/hex.rs) | 变换、编码与测试向量 | 分别显示域元素和十六进制字节 |
| [schnorr.rs](shared/schnorr.rs) | Z04、Z05 | 保存临时标量，生成一次响应，验证共享的群等式 |
| [square_constraint.rs](shared/square_constraint.rs) | Z06、Z07 | 分配公开输入和见证，用三个线性组合写入平方约束并标记名称 |
| [square_circuit.rs](shared/square_circuit.rs) | Z07、Z08 | 用 `FpVar` 实现平方电路，在参数生成与证明生成时复用相同的约束 |

A 组使用 arkworks 0.5，整数算法另用 `num-integer`、`num-bigint` 和 `num-prime` 核对。各示例的依赖见 [Cargo.toml](../Cargo.toml)，精确版本见 [Cargo.lock](../Cargo.lock)。

## 参考资料

- 承诺与哈希到曲线。[CS 355 讲义中的承诺方案](https://www.cs.utexas.edu/~dwu4/notes/CS355LectureNotes.pdf#page=16)、[BLS12-381 G1 映射（RFC 9380 §8.8.1）](https://www.rfc-editor.org/rfc/rfc9380.html#section-8.8.1)
- Schnorr 交互流程与 Fiat–Shamir 变换。[RFC 8235 §3.2](https://www.rfc-editor.org/rfc/rfc8235.html#section-3.2)、[RFC 8235 §3.3](https://www.rfc-editor.org/rfc/rfc8235.html#section-3.3)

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
- Groth16 与 KZG 的 Rust 实现。[`ark-groth16` 0.5.0 参数生成、证明与验证](https://docs.rs/ark-groth16/0.5.0/ark_groth16/struct.Groth16.html)、[`ark-poly-commit` 0.5.0 的 MarlinKZG10](https://docs.rs/ark-poly-commit/0.5.0/ark_poly_commit/marlin/marlin_pc/struct.MarlinKZG10.html)
- PLONK 的算术化、置换论证及 Rust 实现。[PLONK 论文](https://eprint.iacr.org/2019/953)、[`dusk-plonk` 0.22.1 的电路接口](https://docs.rs/dusk-plonk/0.22.1/dusk_plonk/prelude/struct.Composer.html)、[该版本的证明过程](https://docs.rs/crate/dusk-plonk/0.22.1/source/src/compiler/prover.rs)
- 多线性扩展、sum-check、Fiat–Shamir 和 GKR。[Justin Thaler《Proofs, Arguments, and Zero-Knowledge》](https://people.cs.georgetown.edu/jthaler/ProofsArgsAndZK.html)、[arkworks Sumcheck](https://github.com/arkworks-rs/sumcheck)
