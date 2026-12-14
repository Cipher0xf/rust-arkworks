// 第 01 课　变量与类型
// 运行：cargo run --example 01_variables_and_types
// 前置：从这里开始。程序从 main 函数的第一条语句开始执行。
// 目标：能解释 let、mut 和 const 的用途，并能为单个值和一组值选择合适的类型。
// 先想：离开内层作用域后，value 是 5 还是 50？
//
// 预期输出（不含 Cargo 提示）
// 不可变绑定：score = 80
// 可变绑定：attempts = 2
// 遮蔽：外层 value = 5
// 遮蔽：内层 value = 50
// 离开内层：value = 5
// 常量：MAX_POINTS = 100
// 标量：signed = -12, byte = 255, ratio = 2.5, passed = true, symbol = 学
// 改变类型的遮蔽：marker = true
// 算术：sum = 12, integer_quotient = 3, remainder = 1, float_quotient = 3.5
// 元组：count = 3, price = 4.5, mark = 学, first = 3
// 数组：first = 2, len = 3, repeated = [7, 7, 7]

// const 定义常量。要写出类型，等号右边的值必须能在编译时算出。
// 常量名通常用大写字母和下划线。u32 表示 32 位无符号整数。
const MAX_POINTS: u32 = 100;

fn main() {
    // 1. 绑定与修改
    // let 给一个值起名字，这叫绑定。默认不可变，所以 初始化后的 score 不能再次赋值。
    // Rust 会根据写法和用法推断类型。这里没有其他约束，80 推断为 i32。
    let score = 80;
    // println! 输出一行文字。{score} 会在输出时替换成 score 的值。
    println!("不可变绑定：score = {score}");

    let mut attempts: u32 = 1;
    attempts += 1; // 相当于 attempts = attempts + 1。mut 允许修改值，类型仍为 u32。
    println!("可变绑定：attempts = {attempts}");

    // 2. 遮蔽与作用域
    // 再写一次 let 会创建同名的新绑定，称为遮蔽。等号右边先使用旧的 value。
    let value = 4;
    let value = value + 1;
    println!("遮蔽：外层 value = {value}");
    {
        // 用一对大括号划出内层作用域。内层 value 只在这对括号内可见。
        let value = value * 10;
        println!("遮蔽：内层 value = {value}");
    }
    println!("离开内层：value = {value}"); // 这里用的还是外层的 5。
    println!("常量：MAX_POINTS = {MAX_POINTS}");

    // 3. 常见的单值类型
    let signed: i32 = -12; // 有符号整数能表示负数。
    let byte: u8 = 255; // 8 位无符号整数只表示 0 到 255。
    let ratio: f64 = 2.5; // f64 是双精度浮点数，许多小数只能近似表示。
    let passed: bool = true; // 布尔值只有 true 和 false。
    let symbol: char = '学'; // 单引号中的 char 表示一个 Unicode 标量值。
    println!(
        "标量：signed = {signed}, byte = {byte}, ratio = {ratio}, passed = {passed}, symbol = {symbol}"
    );

    // 同名 let 可以改变类型。== 比较两个值是否相等，得到 bool。
    let marker: i32 = 1;
    let marker: bool = marker == 1;
    println!("改变类型的遮蔽：marker = {marker}");

    let sum = 7 + 5;
    let integer_quotient = 7 / 2; // 整数除法去掉小数部分，向零截断。
    let remainder = 7 % 2; // % 取余数。
    let float_quotient = 7.0 / 2.0; // 带小数点的写法使这里执行浮点除法。
    println!(
        "算术：sum = {sum}, integer_quotient = {integer_quotient}, remainder = {remainder}, float_quotient = {float_quotient}"
    );

    // 4. 把多个值放在一起
    // 元组的每个位置可以有不同类型。可以解构出各项，也可以从 .0 开始按位置取值。
    let item: (i32, f64, char) = (3, 4.5, '学');
    let (count, price, mark) = item;
    let first = item.0;
    println!("元组：count = {count}, price = {price}, mark = {mark}, first = {first}");

    // 数组中的元素类型相同，长度固定。[i32; 3] 是类型，[7; 3] 让值 7 重复 3 次。
    let numbers: [i32; 3] = [2, 4, 6];
    let repeated = [7; 3];
    let first = numbers[0]; // 数组索引从 0 开始。这里也用 let 遮蔽了前面的 first。
    let len = numbers.len(); // 长度和索引用 usize，其位宽随目标平台变化。
    // {:?} 用调试格式打印数组，可以看到每个元素。
    println!("数组：first = {first}, len = {len}, repeated = {repeated:?}");

    // 易错点（每次只取消一组代码的注释，观察结果后恢复注释）
    // A. 编译失败。score 声明时没有 mut。
    // score = 90;

    // B. 编译失败。mut 不会改变 attempts 的 u32 类型。
    // attempts = 2.5;

    // C. 编译失败。256 超出了 u8 的范围，可以换用 u16。
    // let too_large: u8 = 256;

    // D. 编译失败。数组中两项的类型不同，可以改用元组 (1, true)。
    // let mixed = [1, true];

    // E. 运行时 panic。长度为 3 的数组只允许索引 0、1、2。
    // black_box 让索引在运行时取值，避免编译器提前诊断固定的越界访问。
    // let bad_index = std::hint::black_box(numbers.len());
    // println!("{}", numbers[bad_index]);
}

// 练习（先预测结果，再改代码运行）
// 1. 把内层 value 改成 value + 10。哪一行输出会变，离开内层后还是 5 吗？
// 2. 把 7 / 2 改成 -7 / 2。结果是 -3 还是 -4？
// 3. 在 numbers 末尾加上 8，同时修改数组类型中的长度。用 len - 1 取最后一项并打印。
//
// 下一课：比较得到的 true 或 false 可以作为 if 条件，让程序选择执行哪段代码。
