// 第 10 课　模块与测试
// 运行：cargo run --example 10_modules_and_tests
// 前置：第 2、3、6 课的分支、函数与 match。
// 目标：用模块组织一条规则，区分调用入口和内部细节，用测试检查边界。
// 先想：29 和 30 分钟分别属于哪一类？哪条测试检查这条分界？
//
// 预期输出（不含 Cargo 提示）
// 0 分钟：未计时
// 15 分钟：短课
// 30 分钟：长课

// 运行本课测试：cargo test --example 10_modules_and_tests
// 测试工具会单独报告结果，正常时显示 2 passed。

// 1. mod 给一组相关代码一个名字。study 与 main 都位于本示例的 crate 根部。
mod study {
    const LONG_LESSON_MINUTES: u32 = 30;

    // 这是模块内部判断长课的规则，外面的 main 通过 duration_label 使用它。
    fn is_long(minutes: u32) -> bool {
        minutes >= LONG_LESSON_MINUTES
    }

    // pub 允许模块外调用此函数。返回的都是字符串字面量，可以借用到程序结束。
    pub fn duration_label(minutes: u32) -> &'static str {
        match minutes {
            0 => "未计时",
            minutes if is_long(minutes) => "长课",
            _ => "短课",
        }
    }

    // 2. tests 是 study 的子模块。cfg(test) 让它只在测试编译时参与构建。
    #[cfg(test)]
    mod tests {
        // super 表示父模块 study。子模块可以访问父模块的私有函数。
        use super::{duration_label, is_long};

        // #[test] 告诉测试工具调用此函数。断言失败会让这一条测试失败。
        #[test]
        fn long_lesson_starts_at_thirty_minutes() {
            assert!(!is_long(29));
            assert!(is_long(30));
        }

        #[test]
        fn labels_cover_all_categories() {
            assert_eq!(duration_label(0), "未计时");
            assert_eq!(duration_label(15), "短课");
            assert_eq!(duration_label(30), "长课");

            // 易错点 2（测试失败）：取消下一行注释，运行本课测试。
            // assert_eq!(duration_label(30), "短课");
            // 断言会显示实际值是“长课”。对照预期先判断规则和测试哪一边需要改。
        }
    }
}

// 3. crate:: 从本示例的 crate 根部找模块。use 让下面可以直接写 duration_label。
use crate::study::duration_label;

fn main() {
    for minutes in [0, 15, 30] {
        println!("{minutes} 分钟：{}", duration_label(minutes));
    }

    // 易错点 1（编译错误）：取消下一行注释，观察 main 能否直接调用私有函数。
    // println!("{}", study::is_long(30));
    // 模块外应调用公开的 duration_label，只有确实需要开放的项目才加 pub。
}

// cargo run --example 10_modules_and_tests 运行本课的 main。cargo test --example 10_modules_and_tests 只运行本课的测试。
// Cargo.toml 为本课配置了 test = true，因此也可以用 cargo test 一起运行这些测试。
//
// 模块还可以拆到文件。若把 study 的内容移到同级的 study.rs，可在本文件写 mod study;。
// 集成测试通常放在 tests/，从外部调用库的公开接口。可对照 Rust 导览第 14 节进一步学习。
//
// 练习（每次修改一项，先写预期再验证）：
// 1. 去掉 use，改在 main 中写 study::duration_label(minutes)，检查输出。
// 2. 把阈值改为 35，先观察哪些断言失败，再按新规则修改断言，覆盖 34 和 35 两个边界值。
// 3. 给 duration_label 增加 60 分钟起的“深度课”分支，检查 59 和 60 的标签。
//    想想新增分支应放在长课分支之前还是之后，再用测试验证。
//
// 学完后：回看手册的自查清单，挑一条还说不清楚的规则，用短例子和测试验证它。
