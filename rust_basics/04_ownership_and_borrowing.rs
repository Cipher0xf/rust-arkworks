// 第 04 课　所有权与借用
// 运行：cargo run --example 04_ownership_and_borrowing
// 前置：第 1～3 课的变量、作用域与函数参数。
// 目标：判断赋值和传参会复制、移动还是借用，解释数据什么时候会被清理。
// 先想：把 String 传给函数后，哪种参数写法允许调用者继续使用它？
//
// 预期输出（不含 Cargo 提示）
// 复制：original = 10, copied = 10
// 移动后的所有者：Rust
// 独立副本：原值 = Rust!, 副本 = Rust
// 函数取得所有权：交给函数
// 共享借用：Rust! / Rust!
// 借用函数读取：Rust!
// 借用后仍拥有：Rust!
// 可变借用：Rust! 学习中
// 解引用修改：21
// 先读后改：开始
// 借用结束后：开始，继续
// 内层资源：临时文本
// 离开内层作用域

fn main() {
    // 1. 复制与移动。先看赋值后原名字是否还能用。
    let original: i32 = 10;
    let copied = original; // i32 实现了 Copy，赋值会复制数值。
    println!("复制：original = {original}, copied = {copied}");

    // String 拥有文本存储，负责在清理时释放它。String::from(...) 创建一个这样的值。
    // String 不实现 Copy。赋值后由 owner 接管同一份文本，source 随后不能再用。
    let source = String::from("Rust");
    let mut owner = source;
    println!("移动后的所有者：{owner}");

    let cloned = owner.clone(); // 显式复制出一份独立的文本。
    owner.push('!');
    println!("独立副本：原值 = {owner}, 副本 = {cloned}");
    // clone 的行为取决于类型。本课的 String 会复制文本，其他类型可能共享同一资源。
    // Copy 由类型决定，与 let 是否带 mut 无关。第 8 课会介绍这类能力如何用 trait 表达。

    let message = String::from("交给函数");
    consume_text(message); // 按值传递 String 像赋值一样移动所有权。
    // 对照上面的 println!。格式化只借用了 owner，consume_text 则接管了 message。

    // 2. 只读时共享借用，需要修改时可变借用。
    // &owner 借出 &String。对这份文本，可以同时有多个共享借用。
    let first_view = &owner;
    let second_view = &owner;
    println!("共享借用：{first_view} / {second_view}");
    show_text(&owner); // 这里 &String 可以转为借用文本的 &str，第 5 课会详解。
    println!("借用后仍拥有：{owner}");

    // 两份共享引用都用完了。现在可以独占地借用 owner，追加一段文字。
    // 若共享借用或另一份可变借用仍有效，就不能同时对同一部分数据发起可变借用。
    append_note(&mut owner);
    println!("可变借用：{owner}");

    let mut number = 20;
    increment(&mut number);
    println!("解引用修改：{number}");

    // 3. 借用何时结束？看后面还会不会用到引用。
    let mut progress = String::from("开始");
    let view = &progress;
    println!("先读后改：{view}"); // 最后一次用 view，借用可以在这里结束。
    progress.push_str("，继续");
    println!("借用结束后：{progress}");

    // 4. 数据何时清理？看当前的所有者什么时候离开作用域。
    {
        let temporary = String::from("临时文本");
        println!("内层资源：{temporary}");
    } // temporary 仍拥有这份文本，所以退出块时会释放其存储。
    println!("离开内层作用域");
    // progress 的借用已结束，但文本仍由 progress 持有，直到 main 结束才清理。

    // 易错点（编译失败）。每次只取消一组代码的注释，观察错误后恢复。
    // cargo check --example 04_ownership_and_borrowing

    // A. 移动后又使用原绑定。只需读取时，改成 let second = &first。
    // let first = String::from("移动");
    // let second = first;
    // println!("{first} / {second}");

    // B. 两份可变借用重叠。先用完 first，再创建 second。
    // let mut text = String::from("独占");
    // let first = &mut text;
    // let second = &mut text;
    // println!("{first} / {second}");

    // C. 共享借用仍有效，又尝试修改。把最后一次读取放到修改前。
    // let mut text = String::from("借用");
    // let shared = &text;
    // append_note(&mut text);
    // println!("{shared}");

    // D. 从不可变的绑定借出可变引用。这里需要声明 let mut fixed。
    // let fixed = String::from("固定");
    // append_note(&mut fixed);

    // E. 引用活得比所指数据久。把所有者放到外层，或把 String 值移出内层。
    // let dangling;
    // {
    //     let short_lived = String::from("短命");
    //     dangling = &short_lived;
    // }
    // println!("{dangling}");
}

// 看参数类型可以判断调用后的变化。

// String 按值接收。函数结束时，text 持有的文本会被清理。
fn consume_text(text: String) {
    println!("函数取得所有权：{text}");
}

// &str 只借来读一段文字，所有权留在调用者一侧。
fn show_text(text: &str) {
    println!("借用函数读取：{text}");
}

// &mut String 借来修改。追加的文字留在调用者拥有的 String 里。
fn append_note(text: &mut String) {
    text.push_str(" 学习中");
}

fn increment(value: &mut i32) {
    // *value 指向调用者的整数。value 绑定无需 mut 就能用它修改该整数。
    *value += 1;
}

// 练习（先预测，再修改、运行核对）
// 1. 将 copied 声明为 mut，赋值为 99 后再打印两份整数，解释 original 为何仍是 10。
// 2. 在 consume_text(message) 后打印 message，观察编译结果。将调用改成 show_text(&message)，再试一次。
// 3. 在 progress.push_str(...) 后再次打印 view，解释借用冲突。把所有对 view 的读取移到追加前，再核对。
//
// 下一课会把同一套所有权规则用在 String、切片和集合上。
