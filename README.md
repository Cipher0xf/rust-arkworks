# Rust 与密码学库学习

`rust_basics/` 提供十个只用标准库的 Rust 基础示例。示例入口和学习顺序见 [Rust 基础课程导览](rust_basics/rust_course_guide.md)，复习语法和概念可查阅 [Rust 基础笔记](rust_basics/rust_notes.pdf)。

`arkworks_basics/A_algebra/` 有 16 个可运行的基础与代数示例，从整数数论、有限域和多项式讲到椭圆曲线、配对和序列化。库接口的导入、调用与适用条件见 [A 组 API 速查](arkworks_basics/algebra_api_notes.pdf)。A、C、Z 三组的学习顺序与前置知识见 [arkworks 课程导览](arkworks_basics/arkworks_course_guide.md)。C 组有 15 个可运行示例，涵盖哈希、消息认证、密钥派生、加密、密钥协商和数字签名。[C 组密码学课程](arkworks_basics/arkworks_course_guide.md#c-常用密码学算法) · [C 组 API 速查](arkworks_basics/cryptography_api_notes.pdf)

## 快速开始

在仓库根目录打开终端。项目使用 Rust 2024 edition，最低需要 Rust 1.85。可以用 `rustc --version` 确认工具链版本。

```sh
cargo run
cargo run --quiet --example 01_variables_and_types
cargo run --quiet --example A00_arkworks_setup
```

`cargo run` 显示学习导航，后两条命令分别运行 Rust 基础第 01 课和 arkworks 第 A00 课。`--quiet` 隐藏常规构建提示，方便核对文件开头的预期输出。运行其他课时，把 `--example` 后的名称换成相应文件名去掉 `.rs` 的部分。

## 学习路线

| 阶段 | 课程 | 学完后试着回答 |
| --- | --- | --- |
| 语法 | 01 [变量与类型](rust_basics/01_variables_and_types.rs) | 给变量重新赋值和再写一次 `let` 有什么区别？ |
| 语法 | 02 [控制流](rust_basics/02_control_flow.rs) | `break`、`continue` 各会让程序走到哪里？ |
| 语法 | 03 [函数](rust_basics/03_functions.rs) | 为什么末尾多一个分号，块的值可能变成 `()`？ |
| 数据 | 04 [所有权与借用](rust_basics/04_ownership_and_borrowing.rs) | 传参时谁取得所有权？引用什么时候会妨碍修改？ |
| 数据 | 05 [字符串与集合](rust_basics/05_strings_and_collections.rs) | 字符串为什么按字节切片？查询不到元素时会得到什么？ |
| 建模 | 06 [结构体、枚举与模式匹配](rust_basics/06_struct_enum_match.rs) | 怎样用枚举表示几种状态，又怎样只借用其中的数据？ |
| 建模 | 07 [Option 与 Result](rust_basics/07_option_and_result.rs) | 缺值和失败分别怎么表示？`?` 会从哪里提前返回？ |
| 复用 | 08 [泛型与 trait](rust_basics/08_generics_and_traits.rs) | 什么操作需要在泛型函数的签名里声明 trait 约束？ |
| 复用 | 09 [闭包与迭代器](rust_basics/09_closures_and_iterators.rs) | `iter`、`iter_mut`、`into_iter` 分别交出什么？筛选何时执行？ |
| 项目实践 | 10 [模块与测试](rust_basics/10_modules_and_tests.rs) | 怎样只公开一个调用入口？怎样用测试验证规则的边界？ |

先通过前 3 课读懂代码，再用第 4、5 课弄清值如何在函数和集合间传递。第 5 课见到的 `Some` 和 `None`，可以在第 6、7 课用模式匹配处理。第 8、9 课把 trait 和借用用到迭代中，第 10 课用模块和测试整理之前学过的规则。

## 每课怎么学

1. 看文件顶部的前置知识和目标，读到函数调用时顺着函数体走一遍。
2. 预测输出，再运行示例并和文件顶部的结果对照。
3. 挑一组反例按注释说明启用，观察结果后恢复。
4. 每次做一道练习，先写下你预期会变的输出或测试结果，再运行验证。

| 观察结果 | 如何验证 |
| --- | --- |
| 编译错误 | 启用反例后执行 `cargo check --example <名称> --offline --locked`，先读第一条主要诊断 |
| 运行时 panic | 用 `cargo run --example <名称>` 执行到出错位置 |
| `None` 或 `Err(...)` | 第 7 课通过匹配处理这两种返回值 |
| 测试断言失败 | 用 `cargo test --example 10_modules_and_tests` 运行断言并比较预期值和实际值 |

命令中的 `<名称>` 是占位符。比如第 4 课的编译检查可以写成 `cargo check --example 04_ownership_and_borrowing --offline --locked`。

## 项目结构和检查命令

`src/main.rs` 是学习导航。每节课有自己的 `main`，由 `Cargo.toml` 中的 `[[example]]` 注册为独立目标。新增课程时，在对应主题目录创建源文件，并为它添加唯一的 example 名称和文件路径。arkworks 示例使用 `Cargo.toml` 的开发依赖。

```sh
cargo fmt --all -- --check
cargo check --all-targets --offline --locked
cargo test --example 10_modules_and_tests --offline --locked
rustdoc --test --edition=2024 rust_basics/rust_course_guide.md
```

这些命令分别检查格式、编译全部目标、运行 Rust 基础第 10 课的单元测试、验证课程导览中的 Rust 代码块。第 10 课也参与默认的 `cargo test`。要自动调整格式，可以运行 `cargo fmt --all`。首次运行或检查 arkworks 示例时，Cargo 需要取得锁文件中的依赖。可联网执行 `cargo fetch --locked`，缓存齐全后再使用 `--offline`。
