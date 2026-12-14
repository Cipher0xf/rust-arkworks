//! 课首的命令和预期输出也是教材的一部分。慢速测试单独运行，避免每次测试都生成 RSA 密钥。
use std::{fs, process::Command};

fn lessons() -> Vec<(String, String)> {
    let mut lessons = Vec::new();
    for directory in [
        "rust_basics",
        "arkworks_basics/A_algebra",
        "arkworks_basics/C_cryptography",
        "arkworks_basics/Z_zero_knowledge",
    ] {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|ext| ext == "rs") {
                let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
                lessons.push((name, fs::read_to_string(path).unwrap()));
            }
        }
    }
    lessons.sort();
    lessons
}

#[test]
fn navigation_matches_lessons_and_guides() {
    let output = Command::new(env!("CARGO_BIN_EXE_arkworks_basics"))
        .output()
        .unwrap();
    assert!(output.status.success());
    let index = String::from_utf8(output.stdout).unwrap();
    let rust = include_str!("../rust_basics/rust_course_guide.md");
    let ark = include_str!("../arkworks_basics/arkworks_course_guide.md");
    let mut ids = std::collections::HashSet::new();

    for (name, source) in lessons() {
        let (id, _) = name.split_once('_').unwrap();
        assert!(ids.insert(id.to_owned()), "课号重复：{id}");
        let command = format!("cargo run --example {name}");
        assert!(index.contains(&command), "导航缺少 {name}");
        assert!(source.starts_with(&format!("// 第 {id} 课　")), "{name}");
        assert!(source.lines().nth(1).unwrap().ends_with(&command), "{name}");
        let guide = if id.starts_with(|c: char| c.is_ascii_digit()) {
            rust
        } else {
            ark
        };
        assert!(guide.contains(&format!("{name}.rs)")), "导览缺少 {name}");
    }
}

#[test]
fn lesson_preview_asks_before_showing_the_answer() {
    for id in ["04", "A04b", "C03c", "Z00", "Z05", "Z08", "Z12", "Z13"] {
        let output = Command::new(env!("CARGO_BIN_EXE_arkworks_basics"))
            .arg(id)
            .output()
            .unwrap();
        assert!(output.status.success());
        let preview = String::from_utf8(output.stdout).unwrap();
        assert!(preview.contains(&format!("cargo run --example {id}_")));
        assert!(preview.contains("先想："));
        assert!(!preview.contains("预期输出"));
    }
}

#[test]
#[ignore = "逐课编译并执行，核对课首输出"]
fn examples_print_expected_lines() {
    for (name, source) in lessons() {
        let (_, block) = source.split_once("// 预期输出（不含 Cargo 提示）").unwrap();
        let expected: Vec<_> = block
            .lines()
            .skip(1)
            .map_while(|line| line.strip_prefix("// "))
            .collect();
        assert!(!expected.is_empty(), "{name} 缺少预期输出");

        let output = Command::new(env!("CARGO"))
            .args(["run", "--locked", "--quiet", "--example", &name])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{name}：{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let actual = String::from_utf8(output.stdout).unwrap();
        assert_eq!(actual.lines().collect::<Vec<_>>(), expected, "{name}");
    }
}
