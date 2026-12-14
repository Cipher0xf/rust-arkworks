//! 课程导航只读取示例的课首注释。运行课程仍由 cargo run --example 完成。
use std::{env, fs, io, path::Path};

const GROUPS: [(&str, &str, &str); 4] = [
    ("rust", "Rust 基础", "rust_basics"),
    ("a", "基础与代数工具", "arkworks_basics/A_algebra"),
    ("c", "常用密码学算法", "arkworks_basics/C_cryptography"),
    ("z", "零知识证明", "arkworks_basics/Z_zero_knowledge"),
];

fn main() -> io::Result<()> {
    let query = env::args().nth(1).unwrap_or_default();
    let mut found = false;

    for (group, title, directory) in GROUPS {
        let list_group = query.is_empty() || query.eq_ignore_ascii_case(group);
        let mut paths = Vec::new();
        for entry in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(directory))? {
            let path = entry?.path();
            if path.extension().is_some_and(|ext| ext == "rs") {
                paths.push(path);
            }
        }
        paths.sort();
        if list_group {
            println!("\n{title}（{directory}/）");
        }
        for path in paths {
            let name = path.file_stem().unwrap().to_string_lossy();
            let Some((id, _)) = name.split_once('_') else {
                continue;
            };
            if !list_group && !query.eq_ignore_ascii_case(id) {
                continue;
            }
            let source = fs::read_to_string(&path)?;
            let mut header = source.lines().map_while(|line| line.strip_prefix("// "));
            let Some(lesson) = header.next().filter(|line| line.starts_with("第 ")) else {
                continue;
            };
            found = true;
            if list_group {
                println!("{lesson}    cargo run --example {name}");
            } else {
                println!("{lesson}\n文件：{directory}/{name}.rs");
                for line in header {
                    println!("{line}");
                }
            }
        }
    }

    if !found {
        eprintln!("找不到「{query}」。用 cargo run 查看课号。");
        std::process::exit(2);
    }
    if query.is_empty() {
        println!("\n按组查看：cargo run -- rust、cargo run -- a、cargo run -- c、cargo run -- z");
        println!("查看单课的前置知识、目标和思考题：cargo run -- A04b");
        println!(
            "课程导览：rust_basics/rust_course_guide.md、arkworks_basics/arkworks_course_guide.md"
        );
    }
    Ok(())
}
