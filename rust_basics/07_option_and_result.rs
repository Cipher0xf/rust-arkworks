// 第 07 课　Option 与 Result
// 运行：cargo run --example 07_option_and_result
// 前置：第 5 课的 get，以及第 6 课的 enum、match、if let 和方法。
// 目标：看懂查询结果中的缺值，区分不同的失败原因，把错误交给调用者处理。
// 先想：输入 "abc" 和 "101" 分别在哪一步被拒绝？
//
// 预期输出（不含 Cargo 提示）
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
    // 1. get 返回 Option<&i32>。用第 6 课的 match 分开处理找到和没找到两种情况。
    let values = [10, 20];
    for index in [1, 9] {
        match values.get(index) {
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
    // copied 把 Option<&i32> 变成 Option<i32>，就能用整数 0 作默认值。
    let fallback = values.get(9).copied().unwrap_or(0);
    println!("Option 默认值：{fallback}");

    // unwrap_or 的参数会在调用前求值。计算默认值开销较大时，可以交给 unwrap_or_else，
    // 它仅在需要默认值时调用传入的闭包。闭包的写法见第 9 课。

    // 2. Result<u32, QuantityError> 用 Ok 携带数量，用 Err 区分解析失败和数量超限。
    for input in ["12", "", "abc", "101"] {
        let label = if input.is_empty() { "\"\"" } else { input };
        match parse_quantity(input) {
            Ok(quantity) => println!("解析 {label}：{quantity}"),
            Err(error) => println!("解析 {label}：{}", error.message()),
        }
    }

    // 3. main 报告错误。sum_quantities 用 ? 把任一解析错误交还给 main。
    for (first, second) in [("7", "8"), ("7", "abc")] {
        match sum_quantities(first, second) {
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

fn sum_quantities(first: &str, second: &str) -> Result<u32, QuantityError> {
    // 在本例中，parse_quantity 和 sum_quantities 的错误类型相同。第一行可展开为：
    // let first_value = match parse_quantity(first) {
    //     Ok(value) => value,
    //     Err(error) => return Err(error),
    // };
    let first_value = parse_quantity(first)?;
    let second_value = parse_quantity(second)?;

    // 任一解析失败时，本次 sum_quantities 会立即返回 Err，后续计算会跳过。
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
