// 第 03 课　函数
// 运行：cargo run --example 03_functions
// 前置：第 1 课的类型、作用域，以及第 2 课的 if 表达式。
// 目标：能写出函数的参数和返回类型，并能判断哪里求值、哪里结束调用。
// 先想：给 add_one 的末尾表达式加分号，为什么编译失败？
//
// 预期输出（不含 Cargo 提示）
// 矩形面积：12
// 加一后的值：6
// 块表达式结果：7
// 负数处理结果：0
// 正数处理结果：8
// 收到参数：6
// 单元类型返回值：()

fn main() {
    // 1. 给函数输入，接收返回值
    // main 是执行的起点。程序走到 rectangle_area(4, 3) 才调用它，返回后从这里继续。
    // 实参 4 和 3 按顺序对应 width 和 height，字面量类型由参数声明推断为 u32。
    let area = rectangle_area(4, 3);
    println!("矩形面积：{area}");

    let next = add_one(5);
    println!("加一后的值：{next}");

    // 2. 看清大括号和分号
    // let 声明新绑定。末尾的 base * 2 + 1 是表达式，会产生值 7。
    let adjusted = {
        let base = 3;
        base * 2 + 1
    }; // 这个分号结束外层 let。若加在块内的最后一行，块的值会变成 ()。
    println!("块表达式结果：{adjusted}");

    // 3. 对照提前返回和正常返回
    // 先计算函数调用的返回值，再将它填到 {} 中打印。
    println!("负数处理结果：{}", clamp_to_zero(-2));
    println!("正数处理结果：{}", clamp_to_zero(8));

    // 4. 观察只负责输出的函数
    let result: () = report_number(6);
    println!("单元类型返回值：{result:?}");

    // 易错点（每次只取消一组代码的注释，观察结果后恢复注释）
    // A. 编译失败。1.5 是浮点字面量，add_one 接收 i32。
    // add_one(1.5);

    // B. 编译失败。rectangle_area 还需要第二个参数。
    // rectangle_area(4);

    // C. 编译失败。内层分号丢弃 2 + 3 的值，右侧整个块得到 ()。
    // let wrong: i32 = { 2 + 3; };
}

// fn 声明函数。函数名通常用小写字母加下划线。
// 参数写法为 名字: 类型，-> u32 声明调用会返回一个 u32。
fn rectangle_area(width: u32, height: u32) -> u32 {
    // 末尾表达式没有分号，其值会交给调用者。示例中的数值较小，乘积能放进 u32。
    width * height
}

fn add_one(value: i32) -> i32 {
    value + 1 // 试着在此行末尾添加分号，函数体的值会变成 ()，与声明的 i32 不符。
}

fn clamp_to_zero(value: i32) -> i32 {
    if value < 0 {
        return 0; // return 结束当前这次调用，后面的 value 不再求值。
    }
    value
}

// 省略箭头和返回类型时，函数默认返回单元类型 ()，它只有一个值 ()。
fn report_number(number: i32) {
    println!("收到参数：{number}");
}

// 练习（先预测，再改代码运行）
// 1. 把 main 中的 base 改成 5，预测块表达式的新结果。
// 2. 定义 fn double(value: i32) -> i32，调用 double(7) 并打印结果。
// 3. 新增 fn bounded(value: i32, max: i32) -> i32。假定 max >= 0，
//    分别处理 value 小于 0、超过 max 和在范围内的情况，再用三组参数验证。
//
// 下一课：本课传递的是 i32、u32 等数值。传递 String 时，调用前后谁能继续使用这个值？
