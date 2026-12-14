// 第 09 课　闭包与迭代器
// 运行：cargo run --example 09_closures_and_iterators
// 前置：第 4、5 课的借用与 Vec，第 7 课的 Option，第 8 课的 trait。
// 目标：用闭包表达筛选和转换规则，判断迭代何时执行、每项是什么类型。
// 先想：若只创建 map 而没有调用 next 或 collect，会处理几项？
//
// 预期输出（不含 Cargo 提示）
// 闭包判断：20 分钟 = false，35 分钟 = true
// 可变捕获：累计 30 分钟
// 手动推进：Some(10)、Some(20)
// 已创建迭代器
// 处理达标课程：35 分钟
// 处理达标课程：45 分钟
// 增加休息时间：[40, 50]
// 借用遍历后仍有 4 项
// 逐项修改后：[11, 21, 36, 46]
// 消费集合求和：114

fn main() {
    // 1. 闭包可以像函数一样被调用，还可以使用定义处的局部变量。
    // `|minutes|` 是参数列表。minimum 在外面定义，闭包借用它来判断是否达标。
    let minimum = 30;
    let meets_minimum = |minutes: i32| minutes >= minimum;
    println!(
        "闭包判断：20 分钟 = {}，35 分钟 = {}",
        meets_minimum(20),
        meets_minimum(35)
    );

    // 闭包也可以可变借用外部变量。add_minutes 每次调用都会修改 total，绑定要写 mut。
    let mut total = 0;
    let mut add_minutes = |minutes| total += minutes;
    add_minutes(10);
    add_minutes(20);
    println!("可变捕获：累计 {total} 分钟"); // add_minutes 已经用完，可以直接读取 total

    // 2. 迭代器记录读到了哪里。next 会更新读取位置，所以 cursor 要写 mut。
    // Iterator 的 next 返回 Option<Self::Item>。这里 Item 是 &i32，有元素时是 Some(&i32)。
    let mut durations = Vec::from([10, 20, 35, 45]);
    let mut cursor = durations.iter();
    let first = cursor.next();
    let second = cursor.next();
    println!("手动推进：{first:?}、{second:?}");
    // 若再调用三次，会依次得到 Some(35)、Some(45)、None。

    // 3. 筛选出较长的课程，再为每项加 5 分钟休息时间。
    // filter 和 map 只准备处理步骤。collect 请求元素时，闭包才逐项执行。
    // iter 给出 &i32，copied 把每项复制成 i32。filter 临时借用当前项来做判断，
    // map 接收通过筛选的 i32。最后的 Vec<i32> 告诉 collect 把结果收集到哪里。
    let pending = durations
        .iter()
        .copied()
        .filter(|minutes| meets_minimum(*minutes))
        .map(|minutes| {
            println!("处理达标课程：{minutes} 分钟");
            minutes + 5
        });
    println!("已创建迭代器");
    let with_breaks: Vec<i32> = pending.collect();
    println!("增加休息时间：{with_breaks:?}");
    println!("借用遍历后仍有 {} 项", durations.len());

    // 4. iter_mut 逐项给出 &mut i32，可以用 * 修改原集合里的元素。
    for minutes in durations.iter_mut() {
        *minutes += 1;
    }
    println!("逐项修改后：{durations:?}");

    // 这里的接收者是 Vec<i32>，into_iter 接管整个 Vec，每项是 i32。
    // sum 推进迭代器并累加所有项。和前面的 collect 一样，它会消费这个迭代器。
    let total: i32 = durations.into_iter().sum();
    println!("消费集合求和：{total}");

    // 易错点 1（编译错误）：取消下一行注释，看看 durations 何时被移动。
    // println!("{durations:?}");
    // 如果求和后还要用原集合，可以改用 durations.iter().sum::<i32>()。

    // 只想取首项时，用 let mut pending = ... 和 pending.next() 替换完整收集。
    // 观察 map 打印了几次，再调用 next() 看它从哪里继续。
}

// 练习（先预测，再验证）：
// 1. 把 minimum 改成 40，写出闭包判断和筛选结果各会如何改变。
// 2. 去掉 copied()，思考 filter 收到的类型。试着改成解引用两次，再检查输出。
// 3. 创建一个 String 标题，用 move || title.len() 定义闭包。调用两次，
//    再试着从闭包外打印 title。解释为什么两次调用成功，外部的读取却无法编译。
//
// 下一课：把课程规则放入模块，再把这些预测写成可重复运行的测试。
