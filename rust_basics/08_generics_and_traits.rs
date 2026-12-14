// 第 08 课　泛型与 trait
// 运行：cargo run --example 08_generics_and_traits
// 前置：第 3 课的函数、第 4 课的借用、第 6 课的 struct 和 impl、第 7 课的类型参数写法。
// 目标：用类型参数复用定义，用 trait 表达共同能力，并说明函数对参数类型的要求。
// 先想：Lesson 和 Note 都实现了 Summary，打印的前缀为什么不同？
//
// 预期输出（不含 Cargo 提示）
// 泛型函数：8 / Rust
// 整数配对：3 / 5
// 文本配对：泛型 / trait
// 共同接口：学习：泛型
// 共同接口：笔记：trait
// 调用后仍可读取：泛型 / trait
// 约束保证比较：true / false

fn main() {
    // 1. 从第 7 课用过的 Option<T> 出发，定义带类型参数 T 的函数。
    // 两次调用独立推断 T。第一次用 i32，第二次用 String。
    let number = identity(8);
    let text = identity(String::from("Rust"));
    println!("泛型函数：{number} / {text}");
    // 想明确指定类型时可写 identity::<i32>(8)，和 parse::<u32>() 的写法一样。

    // 2. 结构体也能使用类型参数。Pair<i32> 和 Pair<String> 共用 Pair<T> 的定义。
    let numbers = Pair::new(3, 5); // 根据两个实参推断为 Pair<i32>。
    println!("整数配对：{} / {}", numbers.first(), numbers.second());

    let words: Pair<String> = Pair::new(String::from("泛型"), String::from("trait"));
    println!("文本配对：{} / {}", words.first(), words.second());

    // 3. Lesson 和 Note 结构相似，也显式实现了同一个 trait，所以可交给同一个函数。
    let lesson = Lesson {
        title: String::from("泛型"),
    };
    let note = Note {
        title: String::from("trait"),
    };
    print_summary(&lesson); // Lesson 使用 Summary 的默认摘要。
    print_summary(&note); // Note 使用自己的摘要。
    println!("调用后仍可读取：{} / {}", lesson.title, note.title);

    // 4. 想在泛型函数中用 ==，就用 PartialEq 告诉编译器，传进来的值能比较是否相等。
    // are_equal 的两次调用分别比较整数和字符串。两个实参都只需借用。
    println!(
        "约束保证比较：{} / {}",
        are_equal(&3, &3),
        are_equal(words.first(), words.second())
    );

    // 易错点。每次只启用一组反例，观察后恢复注释。
    //
    // 1. 编译失败：Pair<T> 的两个字段使用同一个 T。
    // let _mixed = Pair::new(1, true);
    // 需要保存不同类型时，可继续用元组 (1, true)，或定义 Pair<T, U>。
    //
    // 2. 编译失败：整数没有实现 Summary，不能传给 print_summary。
    // print_summary(&42);
    // 要为自定义类型提供这项能力，需要写出对应的 impl Summary for 类型。
    //
    // 3. 编译失败：实现 Summary 时要提供必需的 title 方法。
    // struct Incomplete;
    // impl Summary for Incomplete {}
    // 在 impl 中补上 fn title(&self) -> &str { "待补标题" }，可以继续使用默认的 summary。
    //
    // 4. 编译失败：无约束的 T 没有保证支持 ==。
    // fn are_equal_without_bound<T>(left: &T, right: &T) -> bool {
    //     left == right
    // }
    // 即使只想用整数来调用它，也要在定义处声明 T: PartialEq。
}

// <T> 引入类型参数，T 由调用处的类型决定。同一次调用中，参数和返回值都使用这个类型。
fn identity<T>(value: T) -> T {
    // 按值传入 String 会移动所有权，函数把这个值交给调用者。
    // 如果传的是实现 Copy 的整数，调用者原来的绑定还可继续使用。
    value
}

struct Pair<T> {
    first: T,
    second: T,
}

// impl<T> 声明这组方法也使用 T，再用 Pair<T> 指出把方法加给哪个类型。
impl<T> Pair<T> {
    fn new(first: T, second: T) -> Self {
        Self { first, second }
    }

    // &T 从配对中借用元素。读取不需要调用 clone，也不会移动配对中的字段。
    fn first(&self) -> &T {
        &self.first
    }

    fn second(&self) -> &T {
        &self.second
    }
}

// trait 给一项共同能力起名字。实现 Summary 的类型能提供标题和摘要。
trait Summary {
    // 只有签名的必需方法需要由每个实现提供。这里返回借用的标题。
    fn title(&self) -> &str;

    // 有方法体的 summary 可以直接用，也可以由具体类型重写。
    fn summary(&self) -> String {
        // format! 使用与 println! 相同的格式化写法，把结果放进新的 String。
        format!("学习：{}", self.title())
    }
}

struct Lesson {
    title: String,
}

impl Summary for Lesson {
    fn title(&self) -> &str {
        self.title.as_str()
    }
}

struct Note {
    title: String,
}

impl Summary for Note {
    fn title(&self) -> &str {
        self.title.as_str()
    }

    fn summary(&self) -> String {
        format!("笔记：{}", self.title())
    }
}

// where T: Summary 是 trait 约束，意思是 T 必须实现 Summary。
// 也可以直接写 fn print_summary<T: Summary>(item: &T)。约束较多时，where 便于逐条读。
fn print_summary<T>(item: &T)
where
    T: Summary,
{
    // 约束保证可以调用 summary。参数 &T 只借用数据，调用者保留原来的值。
    println!("共同接口：{}", item.summary());
}

// PartialEq 是标准库提供的 trait，表达用 == 和 != 比较两个值的能力。
fn are_equal<T: PartialEq>(left: &T, right: &T) -> bool {
    left == right
}

// 练习。先预测，再改动一处并运行核对。
// 1. 用 identity('学') 传入 char，再创建一个 Pair<char> 并输出两个元素。
// 2. 删掉 Note 的 summary 方法，保留 title。预测调用 print_summary(&note) 的输出。
// 3. 尝试 are_equal(&lesson, &lesson)，观察为什么编译器拒绝。给 Lesson 加上
//    #[derive(PartialEq)]，确认编译器可根据字段生成 PartialEq 实现。
//
// 下一课：泛型函数通过约束接收有共同能力的类型。第 9 课会看到如何用闭包指定逐项操作，
// 以及迭代器如何让这些操作用于不同的序列。
