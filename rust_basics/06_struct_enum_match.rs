// 第 06 课　结构体、枚举与模式匹配
// 运行：cargo run --example 06_struct_enum_match
// 前置：第 3～5 课的函数、String、共享借用与可变借用。
// 目标：用结构体组合字段，用枚举表示不同状态，通过匹配读出各状态携带的数据。
// 先想：怎样读取已完成状态中的备注，又保留原来的枚举值？
//
// 预期输出（不含 Cargo 提示）
// 结构体：struct，计划 15 分钟
// 方法调用：enum 与 match，计划 30 分钟，较长课程 = true
// 状态：尚未开始
// 状态：学习中（30 分钟）
// 状态：已完成，备注：已完成练习
// match 表达式：较长课
// if let 读取备注：已完成练习

// struct 描述总是一起出现的字段。每门课都有标题和计划时长。
struct Lesson {
    title: String, // 课程拥有自己的标题。
    minutes: u32,
}

impl Lesson {
    // impl 放与 Lesson 有关的函数。new 通常用来构造值，名字可自行选择。
    // Self 在 impl Lesson 内表示 Lesson。minutes 是 minutes: minutes 的简写。
    fn new(title: &str, minutes: u32) -> Self {
        Self {
            title: String::from(title),
            minutes,
        }
    }

    // 有 self 接收者的关联函数叫做方法，可用 lesson.is_long() 调用。
    // &self 对应第 4 课的共享借用，调用后还能使用 lesson。
    fn is_long(&self) -> bool {
        self.minutes >= 30
    }

    // &mut self 可独占地借用并修改课程。这里的分钟数很小，不会发生整数溢出。
    fn add_minutes(&mut self, extra: u32) {
        self.minutes += extra;
    }
}

// enum 列出一个值可能处于的状态。每次只能取其中一个变体。
// 每个变体携带自己需要的数据。例如尚未开始时无需提供完成备注。
enum StudyState {
    NotStarted,
    Learning { minutes: u32 },
    Finished(String),
}

// match 根据值的形状选择分支。下面三种模式恰好覆盖所有状态。
fn show_state(state: &StudyState) {
    // 匹配 &StudyState 时，下面的绑定借用字段。minutes 是 &u32，note 是 &String。
    match state {
        StudyState::NotStarted => println!("状态：尚未开始"),
        StudyState::Learning { minutes } => println!("状态：学习中（{minutes} 分钟）"),
        StudyState::Finished(note) => println!("状态：已完成，备注：{note}"),
    }
}

fn main() {
    // 1. 用字段名直接创建结构体。这里需要为每个字段提供正确类型的值。
    let first = Lesson {
        title: String::from("struct"),
        minutes: 15,
    };
    println!("结构体：{}，计划 {} 分钟", first.title, first.minutes);

    // Lesson::new 用类型名调用。lesson.add_minutes(10) 自动借出 &mut lesson，
    // 因此这里定义的是 let mut lesson。is_long 则只需共享借用。
    let mut lesson = Lesson::new("enum 与 match", 20);
    lesson.add_minutes(10);
    println!(
        "方法调用：{}，计划 {} 分钟，较长课程 = {}",
        lesson.title,
        lesson.minutes,
        lesson.is_long()
    );

    // 2. 分别创建三个枚举变体，借给 show_state 匹配。
    let pending = StudyState::NotStarted;
    let active = StudyState::Learning {
        minutes: lesson.minutes,
    };
    let finished = StudyState::Finished(String::from("已完成练习"));
    show_state(&pending);
    show_state(&active);
    show_state(&finished);

    // 3. match 也可返回值。各分支的结果需要能统一成同一种类型，这里都是 &str。
    // 分支按顺序尝试。给模式加 if 可再检查一个条件，这叫匹配守卫。
    let category = match lesson.minutes {
        0 => "未计时",
        minutes if minutes < 30 => "短课",
        _ => "较长课",
    };
    // 带守卫的分支可能跳过。末尾用 _ 覆盖剩余情况，不给匹配到的值起名字。
    println!("match 表达式：{category}");

    // 4. 只关心一种情况时，用 if let。继续借用 finished，能多次查看同一条备注。
    if let StudyState::Finished(note) = &finished {
        println!("if let 读取备注：{note}");
    }

    // 易错点（编译失败）。每次只取消一组代码的注释，观察错误后恢复。
    // cargo check --example 06_struct_enum_match

    // A. 漏写字段。补齐 minutes，或者调用 Lesson::new。
    // let incomplete = Lesson { title: String::from("字段不全") };

    // B. match 漏掉变体。即使此处创建的是 NotStarted，也需要覆盖所有变体。
    // match pending {
    //     StudyState::NotStarted => {}
    // }

    // C. 按值匹配时，note 取得 String 的所有权，finished 的字段被移出。
    // 若后面还要使用原状态，把匹配的输入改为 &finished。
    // if let StudyState::Finished(note) = finished {
    //     println!("{note}");
    // }
    // show_state(&finished);
}

// D. 编译失败。&self 只能借来读这个结构体。修改普通字段需要 &mut self。
// 取消以下整个 impl 块的注释即可观察，无需调用该方法。
// impl Lesson {
//     fn cannot_edit(&self) {
//         self.minutes += 1;
//     }
// }

// 练习（先预测，再修改、运行核对）
// 1. 把 new 的初始分钟数改为 10，保持增加 10 分钟，预测 is_long 与 category。
// 2. 把 if let 的输入改为 &pending，解释哪条输出消失。试着加一个 else 分支提示当前没有备注。
// 3. 给 StudyState 加上 Paused { minutes: u32 }。先看 show_state 的编译错误，再补分支并调用。
//
// 下一课会用同样的匹配方式处理标准库枚举 Option 和 Result，取出值或处理缺值与失败。
