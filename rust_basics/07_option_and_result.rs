// 第 7 课：Option 与 Result
// 运行：cargo run --example 07_option_and_result
// 前置：第 5 课的 get，以及第 6 课的 enum、match、if let 和方法。
// 目标：看懂查询结果中的缺值，区分不同的失败原因，把错误交给调用者处理。
//
// 预期输出（不含 Cargo 提示）：
// Option 有值：20
// Option 缺值：索引 9 不存在
// if let：首项 = 10
// Option 默认值：0
// 解析 12：12
// 解析 ""：请输入数量
// 解析 abc：请输入有效的非负整数
// 解析 101：数量不能超过 100
// ? 计算 7 + 8：15
// ? 传播 7 + abc：请输入有效的非负整数

use std::num::{IntErrorKind, ParseIntError};

const MAX_QUANTITY: u32 = 100;

fn main() {
    // 一、Option 和 Result 都是标准库里的枚举，可以像第 6 课的枚举一样用 match 处理。
    // 查询可能找不到值，用 Option<T> 表示。T 是值的类型，有值是 Some(value)，缺值是 None。
    // 数组和 Vec 的 get 都会返回 Option。
    let values = [10, 20];
    for index in [1, 9] {
        match values.get(index) {
            // get 返回 Option<&i32>，Some 中的引用指向原数组里的元素。
            Some(value) => println!("Option 有值：{value}"),
            None => println!("Option 缺值：索引 {index} 不存在"),
        }
    }

    // first() 直接查询首项，集合为空时返回 None。只关心有值时，if let 就够了。
    if let Some(first) = values.first() {
        println!("if let：首项 = {first}");
    }

    // 需要一个实际的数字继续计算时，可以按业务规则提供默认值。
    // Some(0) 表示找到了 0，None 表示没找到。使用默认值前，先确定这两种情况能否合并。
    // get 返回 Option<&i32>，因此默认值也写成引用 &0。最前面的 * 读出整数。
    let fallback = *values.get(9).unwrap_or(&0);
    println!("Option 默认值：{fallback}");

    // unwrap_or 的参数会在调用前求值。计算默认值开销较大时，可以交给 unwrap_or_else，
    // 它仅在需要默认值时调用传入的闭包。闭包的写法见第 9 课。

    // 二、解析失败时需要说明原因，用 Result<T, E> 表示。Ok(value) 携带 T 类型的成功值，
    // Err(error) 携带 E 类型的错误。下面观察成功、空输入、无效数字和超出上限四种情况。
    for input in ["12", "", "abc", "101"] {
        let label = if input.is_empty() { "\"\"" } else { input };
        match parse_quantity(input) {
            Ok(quantity) => println!("解析 {label}：{quantity}"),
            Err(error) => println!("解析 {label}：{}", error.message()),
        }
    }

    // 三、由 main 负责报告错误，由 combined_quantity 负责计算和传播。
    for (first, second) in [("7", "8"), ("7", "abc")] {
        match combined_quantity(first, second) {
            Ok(total) => println!("? 计算 {first} + {second}：{total}"),
            Err(error) => println!("? 传播 {first} + {second}：{}", error.message()),
        }
    }

    // 易错点。每次只启用一组反例，观察后恢复注释。
    //
    // 1. 编译失败：Option<i32> 包着一个可能存在的 i32，需要先处理变体。
    // let wrong: i32 = Some(10);
    //
    // 2. 编译失败：这里的 main 返回 ()，无法接收 ? 提前返回的错误。
    // let _quantity = parse_quantity("12")?;
    // 即使传入合法文本，编译器也会检查失败路径。本课在 main 里用 match 处理。
    //
    // 3. 编译失败：unwrap_or 按值接收 Option，带有 String 的 Option 会被移动。
    // let owned = Some(String::from("Rust"));
    // let content = owned.unwrap_or(String::from("默认"));
    // println!("{owned:?} / {content}");
    // 只想查看内容时，用 match &owned 或 owned.as_ref() 获取借用。
    //
    // 4. 运行时 panic：unwrap 对缺值和失败都会触发 panic。expect 可附带出错说明。
    // let unavailable = values.get(9);
    // let _value = unavailable.unwrap();
    // 可以先 cargo check 确认它能编译，再运行观察 panic。预期会发生的缺值应正常处理。
}

// Result 的 E 可以是自定义枚举。解析错误保留原来的 ParseIntError，
// 业务规则被违反时用另一个变体，调用者可以分开处理。
enum QuantityError {
    InvalidNumber(ParseIntError),
    TooLarge,
}

impl QuantityError {
    fn message(&self) -> String {
        match self {
            // if 是第 6 课的匹配守卫。这里要求变体匹配，且解析错误类别为空输入。
            Self::InvalidNumber(source) if source.kind() == &IntErrorKind::Empty => {
                String::from("请输入数量")
            }
            Self::InvalidNumber(_) => String::from("请输入有效的非负整数"),
            Self::TooLarge => format!("数量不能超过 {MAX_QUANTITY}"),
        }
    }
}

fn parse_quantity(text: &str) -> Result<u32, QuantityError> {
    // parse::<u32>() 指定解析目标为 u32。空输入、带负号或超出 u32 范围都会解析失败。
    // 本例按原始文本解析。若业务允许首尾空格，可以先调用 text.trim()。
    let quantity = match text.parse::<u32>() {
        Ok(value) => value,
        Err(source) => return Err(QuantityError::InvalidNumber(source)),
    };

    // 数字能解析成功，还要满足本课的数量上限。
    if quantity > MAX_QUANTITY {
        return Err(QuantityError::TooLarge);
    }
    Ok(quantity)
}

fn combined_quantity(first: &str, second: &str) -> Result<u32, QuantityError> {
    // 在本例中，parse_quantity 和 combined_quantity 的错误类型相同。第一行可展开为：
    // let first_value = match parse_quantity(first) {
    //     Ok(value) => value,
    //     Err(error) => return Err(error),
    // };
    let first_value = parse_quantity(first)?;
    let second_value = parse_quantity(second)?;

    // 任一解析失败时，本次 combined_quantity 会立即返回 Err，后续计算会跳过。
    // 两个数量各自最多为 100，相加最多为 200。
    Ok(first_value + second_value)
}

// 补充：Result 的 ? 可以通过 From 实现把内层错误转换为外层错误。
// 在返回 Option 的函数里也可用 ?，遇到 None 会提前返回 None。两种类型需要显式转换。
//
// 练习。先预测，再改动一处并运行核对。
// 1. 将查询索引 9 改为 0，确认 match 执行哪个分支，拿到的值是什么。
// 2. 给解析输入增加 "100"、" 12 " 和 "-1"，区分解析失败和超过数量上限。
// 3. 给参数组合增加 ("abc", "8")。在解析 second 前临时打印提示，验证错误出现在哪一步。
//
// 下一课：Option<T> 与 Result<T, E> 用类型参数承载不同的数据。第 8 课会定义自己的泛型。
