// 第 05 课　字符串与集合
// 运行：cargo run --example 05_strings_and_collections
// 前置：第 4 课的所有权与借用，第 2 课的 for 循环。
// 目标：区分 String 和 &str，按 UTF-8 字符边界切片，用 get 查询 Vec 和 HashMap。
// 先想：“你好a”的 0..1 和 0..3 都在长度范围内，为什么只有一个能取到文本？
//
// 预期输出（不含 Cargo 提示）
// 借用视图：Rust
// 可增长字符串：Rust 基础!
// UTF-8：字节数 = 7, Unicode 标量数 = 3
// 合法切片：你好
// 字节范围 0..1：None
// 字节范围 0..3：Some("你")
// Vec：values = [10, 25, 30, 40], len = 4
// Vec 查询：索引 1 = Some(25), 索引 9 = None
// Vec 遍历求和：105
// HashMap 查询：Rust = Some(95), Go = Some(88)
// HashMap 状态：键数量 = 2, 包含 Python = false

use std::collections::HashMap; // 从标准库引入名字，下面就能直接写 HashMap。

fn main() {
    // 1. String 拥有文本，&str 借用一段文本。
    let literal: &str = "Rust"; // 借用程序中的固定文字。
    let mut title = String::from(literal); // 复制文字，得到自己拥有的 String。
    let view = title.as_str(); // 借用 title 中的文字，不需要复制。
    println!("借用视图：{view}");

    // view 已经用完。现在可以借用 title 进行修改。
    title.push_str(" 基础"); // push_str 接收一段 &str。
    title.push('!'); // push 接收一个 char。
    println!("可增长字符串：{title}");
    // 函数若只需读文字，通常接收 &str，可接受字面量和 String 的视图。

    // 2. String 和 &str 中的文本都用 UTF-8 编码。一个 Unicode 标量值占一到四个字节。
    // char 对应一个标量值。人眼看到的一个字符可能由多个标量值组成。
    let unicode = "你好a";
    let byte_count = unicode.len(); // 两个汉字各 3 字节，a 占 1 字节。
    let scalar_count = unicode.chars().count(); // 依次读取 char，再统计个数。
    println!("UTF-8：字节数 = {byte_count}, Unicode 标量数 = {scalar_count}");

    // “你”占字节 0..3，“好”占 3..6，“a”占 6..7。
    // 只有 0、3、6、7 是这个文本的字符边界。0..6 正好包含两个汉字。
    let greeting: &str = &unicode[0..6];
    println!("合法切片：{greeting}");
    // 0..1 的末端切进了“你”的中间。get 会返回 None，表示取不到。
    println!("字节范围 0..1：{:?}", unicode.get(0..1));
    println!("字节范围 0..3：{:?}", unicode.get(0..3));

    // 3. Vec 像一个可以增长的数组。Vec<i32> 表示每个元素都是 i32。
    let mut values: Vec<i32> = vec![10, 20, 30];
    values.push(40);
    values[1] = 25; // 索引从 0 开始，所以改的是第二项。
    println!("Vec：values = {values:?}, len = {}", values.len());

    // get 返回 Option<&i32>。Some(25) 表示借到了对应的值，None 表示索引不存在。
    // {:?} 按调试格式显示结果。第 7 课会讲如何取出 Some 里的值。
    println!(
        "Vec 查询：索引 1 = {:?}, 索引 9 = {:?}",
        values.get(1),
        values.get(9)
    );

    // &values 可以作为 &[i32] 传给函数。函数只借用元素，之后还能使用 values。
    let total = sum_values(&values);
    println!("Vec 遍历求和：{total}");

    // 4. HashMap 用键找值。本例用课程名称做键，分数做值。
    let mut scores: HashMap<&str, i32> = HashMap::new();
    scores.insert("Rust", 90);
    scores.insert("Go", 88);
    let previous = scores.insert("Rust", 95); // 更新已有的键，返回旧分数。
    assert_eq!(previous, Some(90));

    // get 只借用值。HashMap 的遍历没有固定顺序，这里按键分别查询。
    println!(
        "HashMap 查询：Rust = {:?}, Go = {:?}",
        scores.get("Rust"),
        scores.get("Go")
    );
    println!(
        "HashMap 状态：键数量 = {}, 包含 Python = {}",
        scores.len(),
        scores.contains_key("Python")
    );

    // 易错点。每次只取消一组代码的注释，观察结果后恢复。

    // A. 编译失败。&str 借用文本，不能追加新字节。需要增长时，使用 String。
    // let borrowed = "Rust";
    // borrowed.push_str("!");

    // B. 编译失败。字符串不支持按整数索引。按字节访问可用 as_bytes()，
    // 按 Unicode 标量值访问可用 chars()。
    // let first = title[0];

    // C. 编译失败。Vec 的元素类型必须相同。不同类型的固定字段可以放进元组。
    // let mixed = vec![1, true];

    // D. 运行时 panic。[] 能按范围截取字符串，但端点必须合法。
    // println!("错误切片：{}", &unicode[0..1]);

    // E. 运行时 panic。索引为 len() 时已经越界。可能取不到时，使用 get。
    // let missing_index = values.len();
    // println!("错误索引：{}", values[missing_index]);
}

// &[i32] 借用一段连续的整数。数组与 Vec 都可以借出这样的切片。
fn sum_values(values: &[i32]) -> i32 {
    let mut total = 0;
    for value in values {
        total += *value; // value 是 &i32，*value 读出整数。
    }
    total
}

// 练习（先预测，再修改、运行核对）
// 1. 把 unicode.get(0..1) 改为 unicode.get(3..6)，预测查询结果。再试一次越界范围。
// 2. 比较 sum_values(&values[1..3]) 和 sum_values(&[25, 30]) 的结果，解释两处借用了哪些元素。
// 3. 先插入 ("Python", 80)，再插入 ("Rust", 100)。复核键的总数和查询结果，解释差异。
//
// 下一课会用结构体组合多个字段，并用枚举表示不同状态。学会匹配枚举后，
// 第 7 课会回来处理这里的 Some 和 None，第 9 课会详解 chars() 与 for 使用的迭代器。
