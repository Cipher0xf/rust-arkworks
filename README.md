# Rust、代数、密码学与零知识证明实践

用 59 个独立示例学习 Rust 和密码学库。每节课从一个可以预测的问题开始，运行后用输出、断言或测试检查答案。

| 课程 | 内容 | 在线阅读 | 离线笔记 |
| --- | --- | --- | --- |
| Rust 基础 · 10 课 | 从变量和所有权到泛型、迭代器与测试 | [课程索引与语法手册](rust_basics/rust_course_guide.md) | [Rust 基础手册](rust_basics/rust_notes.pdf) |
| A 组 · 20 课 | 从整数模运算到有限域、多项式、曲线与配对 | [代数导览](arkworks_basics/arkworks_course_guide.md#a-基础与代数工具) | [代数 API 速查](arkworks_basics/algebra_api_notes.pdf) |
| C 组 · 15 课 | 哈希、认证、加密、密钥协商与签名 | [密码学导览](arkworks_basics/arkworks_course_guide.md#c-常用密码学算法) | [密码学 API 速查](arkworks_basics/cryptography_api_notes.pdf) |
| Z 组 · 14 课 | 承诺、Schnorr、Fiat–Shamir、R1CS、Groth16、KZG、PLONK 与 Sum-check | [零知识证明导览](arkworks_basics/arkworks_course_guide.md#z-常用零知识证明协议) | [源码注释与练习](arkworks_basics/Z_zero_knowledge/) |

Z 组五个单元（Z00～Z13）均可运行。用 `cargo run -- z` 查看全部课号和命令。

## 快速开始

在仓库根目录打开终端。项目使用 Rust 2024 edition，最低版本为 1.85。首次运行示例时 Cargo 可能需要联网下载依赖。若要离线学习，先联网执行 `cargo fetch --locked`。

```sh
rustc --version
cargo run --quiet -- 01
cargo run --quiet --example 01_variables_and_types
```

第二条命令读出课前问题，第三条运行演示。修改内层的 `value`，再运行一次，检查离开作用域后外层的值是否改变。

| 想做什么 | 在仓库根目录执行 |
| --- | --- |
| 查看全部课号和运行命令 | `cargo run` |
| 只看一组 | `cargo run -- rust`、`cargo run -- a`、`cargo run -- c` 或 `cargo run -- z` |
| 按完整课号查看源码路径、前置知识和思考题 | `cargo run -- A04b` |
| 运行单课 | `cargo run --quiet --example A04b_linear_systems` |
| 检查编译反例，读完诊断后恢复注释 | `cargo check --example 04_ownership_and_borrowing` |
| 运行第 10 课的边界测试 | `cargo test --example 10_modules_and_tests` |

## 学习路线

1. **Rust 基础**　01～03 练习读懂表达式，04～05 跟踪所有权与借用，06～07 表达状态和错误，08～10 用泛型、迭代器和测试组织代码。导览按课号链接到手册对应小节。
2. **代数**　从 `A00` 开始。先手算小例子，再比较手写实现和库调用。注意区分整数、域元素、曲线点，以及系数表和求值表。
3. **密码学**　从 `C01a` 开始。核对公开向量后，每次只改一个输入，记录是解析失败、验证失败，还是运算成功却得到不同结果。
4. **零知识证明**　先运行 `cargo run --example Z00_statement_and_witness`，区分见证与公开输入。读到 Z04、Z05 时，分别标出谁知道见证、谁生成挑战、验证者最后检查什么。Z06～Z08 回到 `x² = y`，从手写约束走到 Groth16，观察验证者怎样在看不到 `x` 的情况下验证证明。Z09～Z12 从多项式求值证明走到 PLONK。最后在 Z13 用两轮 Sum-check 核对 A09 的布尔点求和。

课首的预期输出对应未修改的示例。做练习时先写下新预期，再同步调整有关断言。公开测试密钥、小参数和手写算法都用于教学，不要直接用于实际业务。

## 目录与检查

`rust_basics/` 存放 Rust 课程。`arkworks_basics/` 下的 `A_algebra/`、`C_cryptography/` 和 `Z_zero_knowledge/` 分别存放代数、密码学和零知识证明课程，`shared/` 存放跨课复用的实现。每个示例都由根目录的 [Cargo.toml](Cargo.toml) 显式注册。Rust 基础课源码只使用标准库，整个包的示例共用开发依赖。

```sh
cargo fmt --all -- --check
cargo check --all-targets --locked
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
rustdoc --test --edition=2024 rust_basics/rust_course_guide.md
cargo test --locked --test lessons -- --ignored
```

默认测试核对导航与导览，并运行第 10 课的单元测试。`rustdoc` 检查 Rust 导览中的代码块，包括预期编译失败的反例。最后一条命令会逐课运行全部示例并核对标准输出，含 RSA 密钥生成，耗时较长。做完练习并恢复示例后再运行这项检查。

新增课程时沿用课号和文件名规则，在课首写明运行命令、前置知识、目标和思考题，预期输出单独成段。更新对应导览与 Cargo 目标后，[导航](src/main.rs)会读取新课的标题。
