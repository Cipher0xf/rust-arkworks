# Rust 基础课程导览

下面的 **01～10 是可运行的课号**，手册的 **1～18 是知识主题**。先按课号打开示例，遇到问题再点同一行的复习链接。离线阅读见 [Rust 基础笔记](rust_notes.pdf)，运行方法见[项目首页](../README.md#快速开始)。

## 课程索引

| 单元 | 课程与源码 | 读代码时先看什么 | 手册 |
| --- | --- | --- | --- |
| 表达式与控制流 | [01 变量与类型](01_variables_and_types.rs) | 标出每一个 `let` 的作用域，区分遮蔽和赋值 | [绑定与类型](#types) |
| 表达式与控制流 | [02 控制流](02_control_flow.rs) | 逐次记录循环变量，区分跳过本轮与退出循环 | [分支与循环](#flow) |
| 表达式与控制流 | [03 函数](03_functions.rs) | 分清块内分号和结束外层 `let` 的分号 | [函数与表达式](#flow) |
| 所有权与数据 | [04 所有权与借用](04_ownership_and_borrowing.rs) | 标出所有者和引用最后一次使用的位置 | [移动](#ownership) · [借用](#borrowing) |
| 所有权与数据 | [05 字符串与集合](05_strings_and_collections.rs) | 画出 UTF-8 字节边界，再读 `get` 的返回值 | [字符串](#strings) · [集合](#collections) |
| 类型与错误 | [06 结构体、枚举与模式匹配](06_struct_enum_match.rs) | 比较匹配值和匹配引用对字段所有权的影响 | [结构体与枚举](#custom-types) |
| 类型与错误 | [07 Option 与 Result](07_option_and_result.rs) | 追踪第一个失败的 `?` 从哪个函数返回 | [错误处理](#errors) |
| 抽象与验证 | [08 泛型与 trait](08_generics_and_traits.rs) | 从函数体中的操作反推所需约束 | [泛型与约束](#traits) |
| 抽象与验证 | [09 闭包与迭代器](09_closures_and_iterators.rs) | 在每一步标注迭代项的类型和实际执行时间 | [迭代器](#iterators) |
| 抽象与验证 | [10 模块与测试](10_modules_and_tests.rs) | 找到公开入口，检查 29 与 30 分钟的分界 | [模块](#modules) · [测试](#testing) |

先执行 `cargo run -- 04` 看问题，再执行 `cargo run --example 04_ownership_and_borrowing`。每次只打开一组注释反例。编译失败时先读第一条诊断，运行时出错则核对触发错误的输入。做完后恢复注释。

## 手册目录

[项目与 Cargo](#project) · [变量与类型](#types) · [控制流与函数](#flow) · [所有权](#ownership) · [借用](#borrowing) · [字符串](#strings) · [集合](#collections) · [自定义类型](#custom-types) · [错误处理](#errors) · [泛型与 trait](#traits) · [迭代器](#iterators) · [模块](#modules) · [测试与调试](#testing)

补充阅读包括[生命周期](#lifetimes)和[智能指针与并发](#pointers)。遇到问题时可查[常见报错](#diagnostics)、[复习自查清单](#checklist)和[官方资料](#references)。

导览中的 Rust 代码块使用 2024 edition 与标准库。执行 `rustdoc --test --edition=2024 rust_basics/rust_course_guide.md` 可验证示例，标记为 `compile_fail` 的片段应当编译失败。

<a id="project"></a>
## 1. 项目结构与 Cargo 命令

| 名称 | 含义 |
| --- | --- |
| package | 由 `Cargo.toml` 管理的包，可以包含多个编译目标 |
| crate | Rust 的编译单元；库、可执行程序和独立示例等目标会分别编译 |
| module | crate 内部组织代码的命名空间，不等于独立的 crate |
| `Cargo.toml` | 包信息、edition、依赖和编译目标配置 |
| `Cargo.lock` | 记录依赖解析结果，通常由 Cargo 维护 |
| `src/main.rs` | 默认可执行程序的 crate 根文件 |
| `src/lib.rs` | 默认库的 crate 根文件；本项目当前没有该文件 |

本项目通过 `Cargo.toml` 中的 `[[example]]` 把 `rust_basics/*.rs` 注册为独立示例。仅把 `.rs` 文件放进任意目录，不会自动成为可运行的 Cargo 目标。

在仓库根目录执行：

```sh
cargo run                                           # 运行默认学习导航
cargo run --example 04_ownership_and_borrowing        # 运行指定课程
cargo check --all-targets --offline --locked          # 编译检查全部目标，不执行程序
cargo fmt --all -- --check                           # 只检查格式，不修改文件
cargo fmt --all                                      # 实际格式化
cargo clippy --all-targets --offline --locked         # 检查常见写法问题，需要 clippy 组件
cargo test --offline --locked                        # 运行默认测试，包含第 10 课
cargo test --example 10_modules_and_tests --offline --locked
```

`--offline` 让 Cargo 离线运行，`--locked` 要求依赖解析沿用当前锁定文件。全目标检查包含 arkworks 示例，依赖需先进入本机缓存。首次使用可联网运行 `cargo fetch --locked`。edition 指定语言规则，Rust 2024 edition 需要 Rust 1.85 或更新版本。

`cargo check` 检查编译问题，要观察运行行为还需要执行程序。默认 `cargo test` 会编译示例，并执行配置了 `test = true` 的第 10 课测试。用 `--example 10_modules_and_tests` 可以专门运行该课的测试。

核对：[Cargo 编译目标](https://doc.rust-lang.org/cargo/reference/cargo-targets.html)、[`cargo test`](https://doc.rust-lang.org/cargo/commands/cargo-test.html)。

<a id="types"></a>
## 2. 变量、常量与基础类型

### 2.1 绑定与可变性

| 写法 | 规则 |
| --- | --- |
| `let x = 1;` | 默认不可变，不能再次赋值 |
| `let mut x = 1;` | 允许赋值，绑定的类型仍然固定 |
| `let x = ...;` 再次声明 | 遮蔽旧绑定，可以改变类型，也可以改变可变性 |
| `const LIMIT: u32 = 100;` | 必须标明类型，值由常量表达式确定，不能加 `mut` |
| `static` | 表示有固定存储位置的静态项；与 `const` 不是同一概念，基础阶段先掌握 `const` |

```rust
fn main() {
    let mut count = 1;
    count += 1;
    let count = count.to_string(); // 新绑定：i32 变为 String，而且不再是 mut
    assert_eq!(count, "2");

    const MAX_RETRIES: u32 = 3;
    assert_eq!(MAX_RETRIES, 3);
}
```

遮蔽不会重命名或修改旧值的类型；内层作用域中的遮蔽结束后，仍可访问外层绑定。`mut` 与值是否会移动没有直接关系。

### 2.2 常见类型

| 类型 | 用途与注意事项 |
| --- | --- |
| `i8`～`i128`、`isize` | 有符号整数；`isize` 的宽度与目标平台有关 |
| `u8`～`u128`、`usize` | 无符号整数；集合长度与索引通常使用 `usize` |
| `f32`、`f64` | 浮点数，存在舍入误差；不要默认十进制小数能精确表示 |
| `bool` | 只有 `true`、`false`，整数不能直接充当条件 |
| `char` | 单引号表示一个 Unicode 标量值，大小为 4 字节 |
| `(T, U)` | 元组，可以容纳不同类型；用 `.0`、`.1` 或解构访问 |
| `[T; N]` | 固定长度数组，长度是类型的一部分 |
| `&[T]` | 借用一段连续元素的切片，长度在运行时携带 |
| `()` | 单元类型，只有一个值 `()`；无业务返回值的函数常返回它 |
| `!` | 永不正常返回的类型，例如发散函数的返回类型；基础阶段认识即可 |

没有其他约束时，整数字面量通常推断为 `i32`，浮点字面量通常为 `f64`；也可以写 `1_u64`、`2.0_f32` 指定类型。整数除法丢弃小数部分，例如 `7 / 2 == 3`。

### 2.3 转换、范围与溢出

```rust
fn main() {
    let small: u8 = 42;
    let wide: u32 = u32::from(small);      // 已有 From 实现的无失败转换
    let checked = u8::try_from(300_u16);   // 可能失败，返回 Result
    assert_eq!(wide, 42);
    assert!(checked.is_err());
    assert_eq!(300_u16 as u8, 44);         // 截断；as 不负责报告越界
    assert_eq!(255_u8.checked_add(1), None);
    assert_eq!(255_u8.wrapping_add(1), 0);
    assert_eq!(255_u8.saturating_add(1), 255);
}
```

普通整数运算是否检查溢出受编译配置影响：默认开发配置通常检查并 panic，默认发布配置通常回绕。需要确定行为时，用 `checked_*`、`wrapping_*`、`saturating_*` 或 `overflowing_*` 明确表达；编译期可判断出的溢出也可能直接被拒绝。

**易错点：**`as` 不是通用的安全转换；浮点数也不适合直接代替精确计数或有限域元素。

核对：[基础类型与溢出](https://doc.rust-lang.org/book/ch03-02-data-types.html)、[`TryFrom`](https://doc.rust-lang.org/std/convert/trait.TryFrom.html)、[`u8` 运算 API](https://doc.rust-lang.org/std/primitive.u8.html)。

<a id="flow"></a>
## 3. 控制流、函数与表达式

- `if` 和 `match` 都可以产生值；作为值使用时，各分支结果须能统一为同一类型。
- `loop` 可用 `break value` 交出结果；普通 `while` 和 `for` 不能这样返回值。
- `break` 退出所在循环，`continue` 进入下一轮；嵌套循环可用 `'outer` 等标签指定目标。
- `0..3` 包含 0、1、2；`0..=3` 还包含 3。
- `&&`、`||` 短路求值；按位运算使用 `&`、`|`、`^`。
- 函数参数写明类型；末尾表达式通常省略分号，`return` 用于提前返回。

```rust
fn add_one(value: i32) -> i32 {
    value + 1
}

fn main() {
    let value = {
        let base = 3;
        base * 2
    };
    let label = if value > 5 { "较大" } else { "较小" };
    assert_eq!((add_one(value), label), (7, "较大"));
}
```

**易错点：**`{ 2 + 3 }` 的值是 `5`，`{ 2 + 3; }` 的值是 `()`。块内部的分号与外层 `let x = { ... };` 的结束分号作用不同。函数调用不会因为定义位置在前面而自动执行。

<a id="ownership"></a>
## 4. 所有权、移动、复制与克隆

先问三个问题：**谁拥有这个值？这次操作移动还是借用？所有者什么时候被清理？**

| 操作 | 行为 |
| --- | --- |
| 对非 `Copy` 值赋值、按值传参、返回 | 通常移动所有权，旧位置不能再按完整值使用 |
| 对 `Copy` 值做同样操作 | 隐式复制，原值仍可用 |
| `&value`、`&mut value` | 借用，不转移被借用值的所有权 |
| `value.clone()` | 显式调用该类型的克隆逻辑，开销和共享行为由类型决定 |
| 拥有资源的值离开作用域 | 通常通过 `Drop` 等清理机制释放其负责的资源 |

```rust
fn main() {
    let source = String::from("Rust");
    let owner = source;               // 移动；source 不再可用
    let mut independent = owner.clone();
    independent.push('!');
    assert_eq!(owner, "Rust");
    assert_eq!(independent, "Rust!");

    let x = 10;
    let y = x;                       // i32 实现 Copy，x 仍可用
    assert_eq!(x + y, 20);
}
```

反例：使用已移动的 `String`，应当编译失败。

```rust,compile_fail
fn main() {
    let first = String::from("Rust");
    let second = first;
    println!("{first} / {second}");
}
```

**易错点：**

- 移动不等于深拷贝，也不是把原变量改成空值；不要用“在栈上还是在堆上”直接判断是否 `Copy`。
- `String`、`Vec<T>` 不实现 `Copy`；共享引用 `&T` 实现 `Copy`，可变引用 `&mut T` 不实现 `Copy`。
- `Copy` 要求同时实现 `Clone`；不能为实现了 `Drop` 的类型实现 `Copy`。
- `String::clone()` 复制文本；`Rc::clone()`、`Arc::clone()` 增加引用计数，共享同一底层值。
- `println!("{value}")` 通常借用格式化参数；`dbg!(value)` 按值接收并返回它，非 `Copy` 值可能被移动。
- 借用结束不等于所有者被释放；`drop(value)` 则会消费传入的值。资源也可能因主动泄漏或引用环而不能按预期回收。

<a id="borrowing"></a>
## 5. 借用、引用与参数设计

### 5.1 共享与独占

对于普通数据，同一部分数据在借用有效期间，可以有多个共享借用 `&T`，或一个独占的可变借用 `&mut T`。不能让它们以冲突方式重叠，也不能让引用活得比所指数据更久。内部可变性见第 15 节。

```rust
fn append_mark(text: &mut String) {
    text.push('!');
}

fn main() {
    let mut text = String::from("Rust");
    let view = &text;
    assert_eq!(view, "Rust");          // view 最后一次使用
    append_mark(&mut text);           // 借用不再冲突
    assert_eq!(text, "Rust!");

    let mut count = 1;
    let reference = &mut count;       // reference 绑定本身无需 mut
    *reference += 1;                  // 通过引用修改所指值
    assert_eq!(count, 2);
}
```

普通局部引用的借用范围常由使用位置决定，未必一直持续到右花括号。若在修改 `text` 后再次使用 `view`，上面的借用关系就可能不再成立。[官方借用说明](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)

### 5.2 如何选择参数

| 需求 | 常见参数形式 | 调用后的结果 |
| --- | --- | --- |
| 接管字符串并保存或消费 | `String` | 非 `Copy` 实参移动给函数 |
| 只读一段文本 | `&str` | 借用，兼容字符串字面量与 `String` 的文本视图 |
| 修改或增长调用者的字符串 | `&mut String` | 调用者需要能提供可变借用 |
| 只读连续元素 | `&[T]` | 可接收数组或 `Vec<T>` 的切片 |
| 修改元素，保持切片长度 | `&mut [T]` | 修改这段已有元素 |
| 需要 `push`、`pop` 等增长操作 | `&mut Vec<T>` | 可修改集合长度 |

`let mut r = &value` 允许重新绑定 `r`，不允许通过共享引用修改普通数据；`let r = &mut value` 则允许通过 `*r` 修改数据。两种 `mut` 的位置含义不同。

如果后面还要用 `&values[0]`，就不能在中间调用 `values.push(...)`。`push` 需要独占借用整个 `Vec`，即使容量足够也会和已有的共享借用冲突。可先用完引用，再调用 `push`。

<a id="strings"></a>
## 6. 字符串、UTF-8 与切片

| 类型或操作 | 含义 |
| --- | --- |
| `String` | 拥有可增长的 UTF-8 文本 |
| `str` / `&str` | `str` 是字符串切片类型；通常通过引用 `&str` 使用 |
| `"Rust"` | 字符串字面量，类型可视为 `&'static str` |
| `'学'` | 一个 `char`，不是字符串 |
| `text.len()` | UTF-8 字节数 |
| `text.chars()` | 按 Unicode 标量值迭代，一个人眼看到的字符可能包含多个标量值 |
| `text.bytes()` | 按字节迭代 |
| `text.get(start..end)` | 按字节范围借用，范围或字符边界不合法时返回 `None` |

```rust
fn main() {
    let text = "你好a";
    assert_eq!(text.len(), 7);
    assert_eq!(text.chars().count(), 3);
    assert_eq!(text.get(0..3), Some("你"));
    assert_eq!(text.get(0..1), None);   // 截断 UTF-8 编码，不是合法边界

    let mut owned = String::from("Rust");
    owned.push('!');
    owned.push_str(" 学习中");
    let borrowed: &str = owned.as_str();
    assert_eq!(borrowed, "Rust! 学习中");
}
```

**易错点：**

- `String` / `str` 不支持 `text[0]` 这样的整数索引；`&text[0..1]` 是字节范围切片，可能在运行时 panic。
- `text.chars().nth(n)` 从开头依次跳过 `n` 个标量值，再取下一项，从 0 开始计数。
- `String::from(view)`、`view.to_owned()` 创建拥有文本的值；`owned.as_str()` 只是借用。
- `left + right` 对字符串通常是 `String + &str`，会消费左侧 `String`；`format!("{left}{right}")` 创建新字符串并借用格式化参数。
- 标准库的 `chars()` 不做字素簇分割；组合字符和部分 emoji 不能简单按一个 `char` 处理。

核对：[`str` 文档](https://doc.rust-lang.org/std/primitive.str.html)。

<a id="collections"></a>
## 7. 常用集合

| 类型 | 适用场景 | 注意事项 |
| --- | --- | --- |
| `Vec<T>` | 连续、可增长、同类型的元素序列 | 索引越界会 panic；`get` 返回 `Option<&T>` |
| `HashMap<K, V>` | 按键查询值 | 键通常需要 `Eq + Hash`，不保证遍历顺序 |
| `HashSet<T>` | 去重与成员查询 | 元素通常需要 `Eq + Hash` |
| `BTreeMap<K, V>` | 按键排序的映射 | 键需要 `Ord` |
| `VecDeque<T>` | 从两端插入或弹出的队列 | 适合队列操作，不保证所有元素处于一个连续切片 |

`Vec` 的 `len` 是已有元素数，`capacity` 是当前分配的元素容量；预分配容量不会创建元素。`get_mut` 返回可选的可变引用；`pop` 返回 `Option<T>`；`remove(index)` 移出元素并移动后续元素，越界会 panic。

```rust
use std::collections::HashMap;

fn main() {
    let mut values = Vec::with_capacity(8);
    assert!(values.is_empty());
    values.push(10);
    values.push(20);
    assert_eq!(values.get(1), Some(&20));
    assert_eq!(values.get(9), None);
    assert_eq!(values.pop(), Some(20));

    let mut counts: HashMap<&str, usize> = HashMap::new();
    for word in ["rust", "cargo", "rust"] {
        *counts.entry(word).or_insert(0) += 1;
    }
    assert_eq!(counts.get("rust"), Some(&2));
}
```

**易错点：**把 `String` 插入集合通常会移动它；查询获得的 `&T` 只是借用。`HashMap::insert` 会替换已有键的值并返回旧值，不能用来直接表达“仅在键不存在时插入”；这种情况可用 `entry`。

<a id="custom-types"></a>
## 8. 结构体、枚举与模式匹配

- `struct` 组合同时存在的字段；`enum` 表示若干变体中的一种，每个变体可携带不同数据。
- `impl Type` 定义关联函数和方法；`Type::new()` 是常见约定，`new` 不是关键字。
- `Self` 表示当前实现中的类型；`self` 是接收者值。
- `&self` 读取，`&mut self` 修改，`self` 按值接收；对非 `Copy` 类型通常会消费实例。
- `#[derive(...)]` 只生成支持派生的 trait 实现；字段也必须满足相应要求。

```rust
#[derive(Debug)]
struct Lesson {
    title: String,
    minutes: u32,
}

impl Lesson {
    fn is_long(&self) -> bool {
        self.minutes >= 30
    }
}

enum State {
    Pending,
    Finished(String),
}

fn main() {
    let lesson = Lesson { title: "Rust".into(), minutes: 30 };
    assert!(lesson.is_long());
    assert_eq!(lesson.title, "Rust");

    let state = State::Finished(String::from("已完成"));
    let note_len = match &state {
        State::Pending => 0,
        State::Finished(note) => note.len(), // note 为 &String
    };
    assert_eq!(note_len, 9);
    assert!(matches!(State::Pending, State::Pending));
}
```

### 模式匹配速查

| 写法 | 用途 |
| --- | --- |
| `match value { ... }` | 穷尽处理，执行第一个匹配分支 |
| `if let Some(x) = value { ... }` | 只关心一个模式 |
| `while let Some(x) = values.pop() { ... }` | 反复匹配直到不满足 |
| `let Some(x) = value else { return; };` | 不满足模式则进入必须发散的分支，例如 `return`、`break`、panic |
| `(a, b)`、`Type { field, .. }` | 解构元组或结构体 |
| `1..=5`、`A \| B` | 范围模式或多个候选模式 |
| `Some(x) if x > 0` | 带匹配守卫的分支 |
| `_` | 匹配但不绑定值；`_name` 仍是绑定，可能发生移动 |

**易错点：**按值匹配非 `Copy` 字段可能移动它，导致整个原值不能再作为完整值使用；只想查看时优先 `match &value` 或 `if let ... = &value`。`..old` 结构体更新语法也可能移动旧实例中的非 `Copy` 字段。

<a id="errors"></a>
## 9. Option、Result 与错误处理

| 表达 | 语义 | 常见场景 |
| --- | --- | --- |
| `Option<T>`：`Some(T)` / `None` | 有值或缺值 | 集合查询、可选字段 |
| `Result<T, E>`：`Ok(T)` / `Err(E)` | 成功或带原因的失败 | 解析、文件操作、校验 |
| panic | 当前执行路径无法正常继续 | 越界、断言失败、不应发生的状态 |

`None` 和 `Err` 都是正常的返回值，不会仅因出现就自动终止程序。

```rust
use std::num::ParseIntError;

fn sum_text(left: &str, right: &str) -> Result<u32, ParseIntError> {
    let a = left.parse::<u16>()?;
    let b = right.parse::<u16>()?;
    // 两个 u16 的和一定能放进 u32。先拓宽类型，再相加。
    Ok(u32::from(a) + u32::from(b))
}

fn first_length(values: &[String]) -> Option<usize> {
    let first = values.first()?;
    Some(first.len())
}

fn main() {
    assert_eq!(sum_text("2", "3"), Ok(5));
    assert_eq!(sum_text("65535", "65535"), Ok(131_070));
    assert!(sum_text("2", "abc").is_err());
    assert_eq!(first_length(&[]), None);
}
```

### 常见处理方式

| 方法 | 作用与注意事项 |
| --- | --- |
| `match` | 明确处理每一种结果，适合需要不同业务分支时 |
| `?` | 成功时取出值；失败或缺值时从当前函数/闭包提前返回 |
| `unwrap()` / `expect("原因")` | 失败或缺值时 panic；`expect` 可补充上下文 |
| `unwrap_or(default)` | 提供默认值，参数会预先求值 |
| `unwrap_or_else(...)` | 需要默认值时才调用闭包，适合计算开销较大的默认值 |
| `map(...)` | 转换成功值或存在的值，保留外层结构 |
| `and_then(...)` | 串联本身也返回 `Option` / `Result` 的操作，避免嵌套一层 |
| `as_ref()` / `as_mut()` | 借用内部值，避免消费原来的枚举 |
| `map_err(...)` | 转换错误类型或补充错误信息 |
| `ok_or_else(...)` | 把 `Option` 的缺值转换为自定义错误 |

**易错点：**

- 基础场景中，`Result` 的 `?` 用在返回兼容 `Result` 的函数中；`Option` 的 `?` 用在返回 `Option` 的函数中。二者不会自动互相转换。
- `?` 不等于捕获异常；对 `Result`，外层错误类型可通过相应的 `From` 实现接收内层错误。
- `?` 结束的是当前函数或闭包调用，不是只跳出 `if` 或 `for`。
- 不要为了继续运行而随意 `.ok()` 丢弃错误；用户输入失败通常值得保留原因。
- panic 可能展开栈或直接终止进程，取决于构建配置；常规业务失败优先用返回值表达。

核对：[Result 与错误传播](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)。

<a id="traits"></a>
## 10. 泛型、trait 与常用约束

泛型把具体类型变成参数；trait 说明这些类型必须具备哪些行为。一个类型有同名方法，不代表它已经实现相应 trait。

```rust
trait Summary {
    fn title(&self) -> &str;

    fn summary(&self) -> String {
        format!("标题：{}", self.title())
    }
}

struct Note(String);

impl Summary for Note {
    fn title(&self) -> &str {
        &self.0
    }
}

fn same<T: PartialEq>(left: &T, right: &T) -> bool {
    left == right
}

fn describe<T>(value: &T) -> String
where
    T: Summary,
{
    value.summary()
}

fn main() {
    let note = Note(String::from("所有权"));
    assert_eq!(describe(&note), "标题：所有权");
    assert!(same(&3, &3));
}
```

| 写法 | 含义 |
| --- | --- |
| `fn f<T: Trait>(x: T)` | 泛型；调用时确定具体类型，通常使用静态分发 |
| `fn f(x: impl Trait)` | 参数位置的 trait 约束简写；多个这样的参数不要求同一具体类型 |
| `fn f(x: &dyn Trait)` | 借用 trait 对象，使用动态分发；trait 必须满足 dyn 兼容要求 |
| `fn f() -> impl Trait` | 返回一个确定但隐藏的具体类型；不能随意在不同分支返回不同具体类型 |
| `T: A + B` | 同时要求多个 trait |
| `where T: Trait` | 把约束集中到 `where` 子句 |
| `Iterator<Item = u32>` | 约束关联类型 `Item`；它不同于额外声明一个普通泛型参数 |

常见 trait：`Debug` 对应 `{:?}`，`Display` 对应 `{}`；`PartialEq` / `Eq` 表达相等关系，`PartialOrd` / `Ord` 表达排序能力；`Default` 构造默认值；`From` / `Into` 表达已定义的无失败转换，`TryFrom` / `TryInto` 表达可失败转换。

**易错点：**

- 同一个 `T` 在一次调用中代表同一具体类型；需要不同类型时声明 `T, U`。
- 约束写在定义处，不能因为“我只打算传整数”就省略函数体所需的能力。
- 孤儿规则通常要求 trait 或相关实现类型有一方由当前 crate 定义；不能随意给外部类型实现外部 trait。需要时用自己的新类型包装。
- `derive(Debug)` 不会自动实现 `Display`；浮点类型不实现 `Eq` / `Ord`，与 NaN 的比较语义有关。

核对：[trait 与约束](https://doc.rust-lang.org/book/ch10-02-traits.html)、[trait 对象](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)。

<a id="lifetimes"></a>
## 11. 生命周期

生命周期用于描述引用必须保持有效的范围。大多数局部场景可以推断；函数接口存在多个可能的引用关系时，可能需要显式标注。

```rust
fn longer<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() { left } else { right }
}

struct Excerpt<'a> {
    text: &'a str,
}

fn main() {
    let text = String::from("Rust");
    let selected = longer(&text, "Go");
    let excerpt = Excerpt { text: selected };
    assert_eq!(excerpt.text, "Rust");
}
```

这里的 `'a` 约束输入与返回引用的关系，返回引用的使用范围受两个输入共同允许的有效范围限制。它不会延长任何字符串的存活时间。

常见省略规则：每个输入引用获得独立生命周期；只有一个输入生命周期时，它用于输出引用；方法存在 `&self` 或 `&mut self` 时，输出引用通常与接收者关联。不能靠这些规则确定关系时，再显式标注。

**易错点：**不能返回指向局部 `String` 的引用，因为函数结束后该所有者会被清理；需要返回拥有数据的 `String`，或返回对输入数据的有效借用。`&'static str` 表示引用可在整个程序期间有效；`T: 'static` 表示类型不依赖短期借用，不等于这个值永远不会被释放。

核对：[生命周期与省略规则](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)。

<a id="iterators"></a>
## 12. 闭包与迭代器

可边读边运行 [第 9 课的闭包与迭代器示例](09_closures_and_iterators.rs)。

### 12.1 闭包捕获什么

闭包写成 `|参数| 表达式`，可以从周围环境捕获共享引用、可变引用或拥有的值，具体取决于闭包体的使用方式。`move` 要求按值捕获；对 `Copy` 值是复制，对非 `Copy` 值通常是移动。

| 调用约束 | 调用能力 |
| --- | --- |
| `FnOnce` | 允许消费捕获的值；所有闭包都实现它，不保证可以再次调用 |
| `FnMut` | 可以多次调用，调用时可修改捕获状态；也实现 `FnOnce` |
| `Fn` | 可以通过共享引用调用；也实现 `FnMut` 和 `FnOnce` |

```rust
fn main() {
    let mut total = 0;
    {
        let mut add = |value| total += value;
        add(2);
        add(3);
    }
    assert_eq!(total, 5);

    let text = String::from("Rust");
    let show = move || text.len(); // 拥有 text，但不把它移出闭包
    assert_eq!(show(), 4);
    assert_eq!(show(), 4);         // move 闭包仍然可以是 Fn
}
```

`move` 决定捕获方式，`Fn` / `FnMut` / `FnOnce` 则取决于闭包如何使用捕获值；二者不能简单画等号。[官方闭包说明](https://doc.rust-lang.org/book/ch13-01-closures.html)

### 12.2 迭代方式与所有权

以下表格针对 `Vec<T>`：

| 写法 | 迭代项 | 所有权行为 |
| --- | --- | --- |
| `values.iter()` / `for x in &values` | `&T` | 共享借用元素 |
| `values.iter_mut()` / `for x in &mut values` | `&mut T` | 可变借用元素 |
| `values.into_iter()` / `for x in values` | `T` | 消费 Vec，逐个产出拥有的元素 |

`into_iter()` 的一般含义是将“接收者”转换为迭代器；如果接收者本来就是 `&Vec<T>`，产出的仍是引用，不能把方法名一律理解为消费底层集合。

```rust
fn main() {
    let values = vec![1, 2, 3, 4];
    let doubled: Vec<i32> = values
        .iter()
        .copied()                   // &i32 -> i32，需要 Copy
        .filter(|x| *x % 2 == 0)     // filter 的谓词接收对迭代项的引用
        .map(|x| x * 2)
        .collect();
    assert_eq!(doubled, vec![4, 8]);
    assert_eq!(values.len(), 4);     // 原 Vec 没有被消费
    assert_eq!(values.iter().sum::<i32>(), 10);
}
```

`map`、`filter`、`take`、`enumerate`、`zip` 等适配器通常惰性执行；`collect`、`sum`、`count`、`fold`、`for_each` 等操作驱动消费。`any`、`all`、`find` 等可提前结束，不一定遍历全部元素。

**易错点：**只创建 `.map(...)` 而不消费，不会逐项执行闭包；`map` 用来转换元素，单纯产生副作用时可用 `for` 或 `for_each`。`.copied()` 要求元素可 `Copy`，`.cloned()` 调用 `Clone`；`collect()` 常需结果类型注解。基础上可通过 `Iterator::next(&mut self) -> Option<Self::Item>` 理解推进过程。

核对：[迭代器与惰性求值](https://doc.rust-lang.org/book/ch13-02-iterators.html)。

<a id="modules"></a>
## 13. 模块、路径与可见性

| 写法 | 作用 |
| --- | --- |
| `mod tools { ... }` | 定义内联模块 |
| `mod tools;` | 声明外部文件模块，通常从 `tools.rs` 或 `tools/mod.rs` 加载 |
| `use path::Item;` | 把路径引入当前作用域，不负责安装依赖或加载任意源文件 |
| `crate::` / `self::` / `super::` | 从当前 crate 根、当前模块、父模块定位 |
| `pub` | 声明公开项，但外部访问仍受整个模块路径可见性影响 |
| `pub(crate)` | 在当前 crate 内可见 |
| `pub use ...` | 公开重新导出名字，可组织对外 API |

默认私有项可由当前模块及其子模块访问。结构体公开不等于所有字段公开；枚举公开后，其变体对外可见。

```rust
mod study {
    pub struct Plan {
        minutes: u32, // 私有字段，外部不能直接构造或修改
    }

    impl Plan {
        pub fn new(minutes: u32) -> Self {
            Self { minutes }
        }

        pub fn minutes(&self) -> u32 {
            self.minutes
        }
    }
}

use study::Plan;

fn main() {
    let plan = Plan::new(20);
    assert_eq!(plan.minutes(), 20);
}
```

**易错点：**目录结构与模块树需要通过模块声明联系起来；`use` 不会替代 `mod`。添加第三方 crate 还需要在 `Cargo.toml` 声明依赖。当前每课作为独立 example crate 编译，一个示例中的定义不会自动被另一个示例共享。

核对：[模块路径与可见性](https://doc.rust-lang.org/book/ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html)。

<a id="testing"></a>
## 14. 测试、文档、宏与调试

### 14.1 单元测试与集成测试

单元测试通常放在被测代码同文件的 `#[cfg(test)] mod tests` 中。这个子模块可以测试父模块的私有项。第 10 课就是这样检查课程分类的边界。可先运行 [第 10 课的模块与测试示例](10_modules_and_tests.rs)。

```rust,test_harness
fn add(left: i32, right: i32) -> i32 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::add;

    #[test]
    fn adds_positive_and_negative_values() {
        assert_eq!(add(2, -1), 1);
    }
}
```

集成测试位于 `tests/`。本项目的 [lessons.rs](../tests/lessons.rs) 检查导航和课程索引。用 `cargo test --test lessons -- --ignored` 还可以逐课核对预期输出。`cargo test` 不会自动执行任意 Markdown 文件里的代码块。

```sh
cargo test --offline --locked
cargo test --example 10_modules_and_tests --offline --locked
cargo test --example 10_modules_and_tests -- --nocapture
rustdoc --test --edition=2024 rust_basics/rust_course_guide.md
```

最后一条命令验证本手册的 Rust 代码块，其中包括预期编译失败的反例。`-- --nocapture` 把参数传给测试运行器，用来显示测试中的打印输出。

### 14.2 常用语法与工具

| 写法 | 用途与注意事项 |
| --- | --- |
| `//`、`/* ... */` | 普通注释 |
| `///` | 给后面的项写文档，常用来说明 API 与示例 |
| `//!` | 给所在模块或 crate 写文档 |
| `#[test]` | 标记测试函数；`#[cfg(test)]` 在测试配置下启用代码 |
| `#[derive(Debug, Clone)]` | 请求生成相应 trait 实现 |
| `println!` / `eprintln!` | 输出到标准输出 / 标准错误 |
| `dbg!(&value)` | 输出位置与调试表示，并返回表达式值；借用可避免移动所有者 |
| `assert!` / `assert_eq!` | 断言，失败时 panic |
| `todo!()` / `unimplemented!()` | 占位宏，执行到此会 panic |

带 `!` 的宏调用可以使用特殊语法，不应完全按普通函数理解；不是所有宏都会返回 `()`。格式化中的 `{}` 需要 `Display`，`{:?}` 需要 `Debug`，`{:#?}` 可多行打印调试结构。

核对：[测试组织](https://doc.rust-lang.org/book/ch11-03-test-organization.html)、[`cargo test` 参数](https://doc.rust-lang.org/cargo/commands/cargo-test.html)。

<a id="pointers"></a>
## 15. 智能指针与并发入门

这部分先掌握选择依据，遇到实际需求时再展开。

| 类型或概念 | 解决的问题 | 需要记住的边界 |
| --- | --- | --- |
| `Box<T>` | 拥有堆上的值，或为递归结构提供固定大小的间接层 | 单独拥有，不提供共享可变性 |
| `Rc<T>` | 单线程中的共享所有权 | 非线程安全；强引用环可能导致泄漏，可用 `Weak` 打破 |
| `Arc<T>` | 原子引用计数的共享所有权 | 能否跨线程还取决于 `T`；不会自动让内部数据可修改 |
| `Cell<T>` | 用取出、替换等方式实现内部可变性 | 常用于较简单的单线程值 |
| `RefCell<T>` | 通过运行时借用检查实现内部可变性 | 冲突的 `borrow` / `borrow_mut` 会 panic，`try_borrow*` 可返回错误 |
| `Mutex<T>` / `RwLock<T>` | 使用锁同步共享访问 | 需处理锁结果，注意死锁与锁的持有范围 |
| `Send` | 值的所有权可安全转移到另一线程 | 很多类型会自动实现，不等于实现 `Copy` |
| `Sync` | 共享引用可安全跨线程使用 | 与 `&T: Send` 对应，不等于数据完全不可变 |

常见组合：单线程共享可变状态使用 `Rc<RefCell<T>>`；多线程共享可变状态可使用 `Arc<Mutex<T>>`。按需选择，优先考虑是否可以直接传递所有权或使用普通借用。

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let total = Arc::new(Mutex::new(0));
    let shared = Arc::clone(&total);
    let worker = thread::spawn(move || {
        *shared.lock().expect("工作线程获取锁失败") += 1;
    });
    worker.join().expect("工作线程发生 panic");
    assert_eq!(*total.lock().expect("主线程获取锁失败"), 1);
}
```

补充边界：普通 `thread::spawn` 要求闭包满足 `Send + 'static`，直接借用短期局部值通常不行；可移动拥有的值，也可进一步学习 scoped threads。`async fn` 返回 future，创建 future 不等于它已执行，需要执行器驱动；标准库没有提供通用任务运行时。`unsafe` 允许特定低层操作，但不会关闭全部类型与借用检查，调用者仍需满足安全约定。

核对：[智能指针](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html)、[内部可变性](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html)、[共享状态并发](https://doc.rust-lang.org/book/ch16-03-shared-state.html)。

<a id="diagnostics"></a>
## 16. 常见报错与排查顺序

| 现象或诊断 | 优先检查 | 常见处理方向 |
| --- | --- | --- |
| `mismatched types` / E0308 | 期望类型和实际类型，末尾分号 | 补全类型、移除错误分号或明确转换 |
| `type annotations needed` / E0282 | 泛型、`collect`、空集合缺少上下文 | 给绑定或调用补类型，如 `Vec<i32>`、`parse::<u32>()` |
| `use of moved value` / E0382 | 哪一次赋值、传参或解构移动了值 | 借用、调整数据流；确实需要副本时才克隆 |
| `cannot borrow ... as mutable` / E0596 | 所有者是否可变、手里是否只有共享引用 | 按需求修改参数或绑定，不能只机械补 `mut` |
| E0499 / E0502 借用冲突 | 引用创建位置与之后的最后使用位置 | 先完成读取或修改，再发起下一次借用 |
| `does not live long enough` / E0597 | 引用指向的数据何时被清理 | 调整所有者范围，或改为返回拥有的数据 |
| `cannot return ... local variable` / E0515 | 是否返回了局部数据的引用 | 返回拥有值，或借用调用者提供的数据 |
| `trait bound ... is not satisfied` / E0277 | 类型是否实现所需 trait | 增加正确约束、选择合适类型或实现自己的 trait |
| `no method named ...` / E0599 | 类型、接收者、trait 是否引入作用域 | 查方法所属类型与 trait，不要先假定是缺少依赖 |
| `index out of bounds` | 索引是否小于长度 | 用 `get` 或调整边界 |
| `byte index ... is not a char boundary` | UTF-8 切片的字节端点 | 用合法边界或 `get`，明确按字节还是标量处理 |
| `unwrap` / `expect` panic | 实际得到 `None` 还是 `Err` | 补充匹配、传播或有依据的默认值 |

建议顺序：先读第一条主要错误 → 确认类型 → 标出所有者和移动点 → 标出借用的后续使用 → 做最小修改 → 重新编译。不要一开始就到处加 `clone()`、`unwrap()` 或生命周期标注。

可用 `rustc --explain E0382` 查看错误说明；本机安装了文档时，可用 `rustup doc --book`、`rustup doc --std` 打开。

<a id="checklist"></a>
## 17. 复习自查清单

### 语法与数据

- [ ] 能解释 `mut`、遮蔽和 `const` 的区别。
- [ ] 能区分整数、浮点、`char`、字符串、元组、数组与切片。
- [ ] 能判断分号何时使块的结果变成 `()`。
- [ ] 能区分 `loop`、`while`、`for`，解释半开与闭区间。
- [ ] 知道窄化转换和整数溢出需要单独考虑。

### 所有权与接口

- [ ] 能判断赋值、参数传递、返回和解构中哪里发生移动。
- [ ] 能解释 `Copy`、`Clone` 与借用的区别。
- [ ] 能解释 `&T`、`&mut T`、`let mut r` 和 `*r`。
- [ ] 能根据读取、修改、接管的需求选择 `&str`、`&mut String` 或 `String`。
- [ ] 能分别指出借用何时结束、绑定在哪个作用域内可见、拥有值何时清理。
- [ ] 能解释生命周期标注为什么不能修复返回局部引用的问题。

### 建模与错误

- [ ] 能用结构体组合数据，用枚举表示互斥状态。
- [ ] 能在不移动字段的情况下匹配 `&enum`。
- [ ] 能区分 `None`、`Err`、编译错误和 panic。
- [ ] 能解释 `?` 从哪里返回，以及为什么有时需要转换错误类型。
- [ ] 能说明 trait 约束为何必须在泛型定义处满足。

### 集合与工程

- [ ] 知道 UTF-8 字节数、Unicode 标量数与人眼字符数的区别。
- [ ] 能选择 `get`、索引、`entry`，且不依赖 `HashMap` 的遍历顺序。
- [ ] 能判断 `iter`、`iter_mut`、`into_iter` 的元素类型与所有权行为。
- [ ] 能解释 `move` 闭包为什么仍然可能重复调用。
- [ ] 能区分 package、crate、module、`mod`、`use` 和依赖声明。
- [ ] 能运行指定 example、执行编译检查，并判断是否真的运行了测试。
- [ ] 能说明 `Rc` 与 `Arc`、`RefCell` 与 `Mutex` 的适用边界。

每项若只能背出名词，就回到对应示例：先预测结果，再改一处代码，运行验证，最后解释原因。

<a id="references"></a>
## 18. 官方资料入口

- [The Rust Programming Language](https://doc.rust-lang.org/book/)：按主题系统学习。
- [Rust 标准库](https://doc.rust-lang.org/std/)：查询类型、方法、返回值与 trait 实现。
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)：查短示例与常见语法。
- [Cargo Book](https://doc.rust-lang.org/cargo/)：查构建、测试、依赖和目标配置。
- [Rust Reference](https://doc.rust-lang.org/reference/)：遇到精确语义问题时进一步核对。
- [Edition Guide](https://doc.rust-lang.org/edition-guide/)：查不同 edition 的行为与迁移规则。

查具体方法时，先看接收者是 `self`、`&self` 还是 `&mut self`，再看返回的是拥有值、引用、`Option` 还是 `Result`，通常就能判断所有权与错误处理方式。
