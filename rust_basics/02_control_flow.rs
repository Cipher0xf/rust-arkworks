// 第 02 课　控制流
// 运行：cargo run --example 02_control_flow
// 前置：第 1 课的布尔值、比较和可变绑定。
// 目标：能预测执行哪个分支、循环多少次，以及 break 和 continue 会跳到哪里。
// 先想：把分数改成 101，程序会判为通过吗？
//
// 预期输出（不含 Cargo 提示）
// if 分支：通过
// if 表达式：10
// loop 返回值：6
// while 倒计时：3
// while 倒计时：2
// while 倒计时：1
// for 半开区间求和：6
// continue 后的奇数和：9

fn main() {
    // 1. if 选择路径
    // 先把合法性算成布尔值，让分类和奖励使用同一条规则。
    let score = 82;
    let nonnegative = score >= 0;
    // && 表示两个条件都成立。左侧为 false 时，右侧不用再算。
    let valid_score = nonnegative && score <= 100;
    // ! 对布尔值取反。程序从上往下检查，只进入第一个条件成立的分支。
    if !valid_score {
        println!("if 分支：分数无效");
    } else if score >= 60 {
        println!("if 分支：通过");
    } else {
        println!("if 分支：继续努力");
    }

    // 2. 用 if 计算值
    // || 表示至少有一个条件成立。左侧为 true 时，右侧不用再算。
    // 非法分数和不及格都不给奖励。每个分支末尾的整数会成为该分支的值。
    let bonus = if !valid_score || score < 60 {
        0
    } else if score >= 90 {
        20
    } else {
        10
    };
    println!("if 表达式：{bonus}");

    // 3. loop 跑到主动退出
    let mut attempts = 0;
    let result = loop {
        attempts += 1;
        if attempts == 3 {
            // break 可以让 loop 结束并交出一个值。这里 result 得到 6。
            break attempts * 2;
        }
    };
    println!("loop 返回值：{result}");

    // 4. while 在每轮开始前检查条件
    // remaining 一开始就是 0 时，循环体一次也不执行。
    let mut remaining = 3;
    while remaining > 0 {
        println!("while 倒计时：{remaining}");
        remaining -= 1; // 倒数到 0 时，下一次检查条件就会退出。
    }

    // 5. for 逐项遍历
    // 0..4 包含起点 0，不含终点 4。number 依次是 0、1、2、3。
    let mut range_sum = 0;
    for number in 0..4 {
        range_sum += number;
    }
    println!("for 半开区间求和：{range_sum}");

    // 6. continue 跳过当前一轮
    // 1..=5 两端都包含。遇到偶数时，跳过下面的加法，接着处理下一个数。
    let mut odd_sum = 0;
    for number in 1..=5 {
        if number % 2 == 0 {
            continue;
        }
        odd_sum += number;
    }
    println!("continue 后的奇数和：{odd_sum}");

    // 易错点（每次只取消一组代码的注释，观察结果后恢复注释）
    // A. 编译失败。if 要求布尔值。可以显式比较，例如 if score != 0。
    // if 1 {
    //     println!("执行这一分支");
    // }

    // B. 编译失败。这个 if 要产生一个值，各分支的值必须能统一为同一类型。
    // let inconsistent = if score >= 60 { 1 } else { false };

    // C. 能编译，但含义发生变化。把上面奇数求和中的 continue 改成 break，
    // 循环在遇到 2 时就退出，因此只累加到 1。观察后记得改回。
}

// 练习（先预测，再改代码运行）
// 1. 分别把 score 改为 95、59 和 101，比较分支和奖励的输出。
// 2. 把 remaining 的初始值改为 0。接着把 0..4 改为 0..=4，预测求和结果。
// 3. 遍历 1..=10，跳过偶数并在遇到第一个大于 7 的数时退出。解释为何要先判断是否退出。
//
// 下一课：if 和 loop 都可以产生值。接下来把产生这些值的一段逻辑放进可重复调用的函数。
