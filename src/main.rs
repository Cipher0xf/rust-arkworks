// Cargo 默认把 src/main.rs 当作主程序，cargo run 会从这里的 main 函数开始执行。
// 此处展示学习导航。每一课在自己的目录中都有独立的 main，方便逐课阅读和修改。
// println! 后面的 ! 表示它是宏；目前只需把它当作“输出一行文字”的工具。
fn main() {
    println!("Rust 基础学习（rust_basics/）");
    println!("1. 变量与类型：cargo run --example 01_variables_and_types");
    println!("2. 控制流：cargo run --example 02_control_flow");
    println!("3. 函数：cargo run --example 03_functions");
    println!("4. 所有权与借用：cargo run --example 04_ownership_and_borrowing");
    println!("5. 字符串与集合：cargo run --example 05_strings_and_collections");
    println!("6. 结构体、枚举与模式匹配：cargo run --example 06_struct_enum_match");
    println!("7. Option 与 Result：cargo run --example 07_option_and_result");
    println!("8. 泛型与 trait：cargo run --example 08_generics_and_traits");
    println!("9. 闭包与迭代器：cargo run --example 09_closures_and_iterators");
    println!("10. 模块与测试：cargo run --example 10_modules_and_tests");
    println!("学习路线见 README.md。课程导览见 rust_basics/rust_course_guide.md。");
    println!("Rust 基础笔记见 rust_basics/rust_notes.pdf。");
    println!();
    println!("arkworks 基础与代数工具（arkworks_basics/A_algebra/）");
    println!("A00. 项目入门：cargo run --example A00_arkworks_setup");
    println!("A01. 整数模运算与 CRT：cargo run --example A01_integer_modular_arithmetic");
    println!("A02a. 素性检验与因数分解：cargo run --example A02a_primality_and_factorization");
    println!("A02b. 欧拉函数、乘法阶与原根：cargo run --example A02b_totient_and_primitive_roots");
    println!("A03. 有限域：cargo run --example A03_finite_fields");
    println!("A04. 有限域向量与矩阵：cargo run --example A04_field_matrices");
    println!("A05a. 一元多项式：cargo run --example A05a_univariate_polynomials");
    println!("A05b. 插值与消失多项式：cargo run --example A05b_interpolation_and_vanishing");
    println!("A06. 多项式 GCD 与二次扩域：cargo run --example A06_polynomial_gcd_and_extensions");
    println!("A07. 数论变换（NTT）与卷积：cargo run --example A07_ntt_and_convolution");
    println!("A08. Reed–Solomon 码（RS 码）：cargo run --example A08_reed_solomon");
    println!("A09. 多线性扩展（MLE）：cargo run --example A09_multilinear_extension");
    println!("A10a. 椭圆曲线群：cargo run --example A10a_elliptic_curves");
    println!("A10b. 多标量乘法（MSM）：cargo run --example A10b_msm");
    println!("A11. 双线性配对：cargo run --example A11_pairing");
    println!("A12. 规范序列化：cargo run --example A12_canonical_serialization");
    println!();
    println!("常用密码学算法（arkworks_basics/C_cryptography/）");
    println!("C01a. SHA-256：cargo run --example C01a_sha256");
    println!("C01b. 默克尔树哈希与包含证明：cargo run --example C01b_merkle_tree");
    println!("C01c. 有限域哈希（Poseidon）：cargo run --example C01c_poseidon");
    println!("C02a. 消息认证（HMAC-SHA-256）：cargo run --example C02a_hmac");
    println!("C02b. 密钥派生（HKDF）：cargo run --example C02b_hkdf");
    println!("C03a. AES 与 CTR 模式：cargo run --example C03a_aes_and_ctr");
    println!("C03b. 流密码（ChaCha20）：cargo run --example C03b_chacha20");
    println!("C03c. 认证加密（AEAD）：cargo run --example C03c_aead");
    println!("C04. 公钥加密（RSA-OAEP）：cargo run --example C04_rsa_oaep");
    println!("C05a. 密钥协商（X25519）：cargo run --example C05a_x25519");
    println!("C05b. 曲线 ElGamal 加解密：cargo run --example C05b_elgamal");
    println!("C05c. 公钥混合加密（HPKE）：cargo run --example C05c_hpke");
    println!("C06a. Ed25519 签名：cargo run --example C06a_ed25519");
    println!("C06b. ECDSA 签名（P-256）：cargo run --example C06b_ecdsa");
    println!("C06c. RSA-PSS 签名：cargo run --example C06c_rsa_pss");
    println!();
    println!("arkworks 课程导览见 arkworks_basics/arkworks_course_guide.md。");
    println!("A 组 API 速查见 arkworks_basics/algebra_api_notes.pdf。");
    println!("C 组 API 速查见 arkworks_basics/cryptography_api_notes.pdf。");
}
