// Cargo 默认把 src/main.rs 当作主程序，cargo run 会从这里的 main 函数开始执行。
// 此处展示学习导航。每一课在自己的目录中都有独立的 main，方便逐课阅读和修改。
// println! 后面的 ! 表示它是宏；目前只需把它当作“输出一行文字”的工具。
fn main() {
    println!("Rust 基础学习（rust_basics/）");
    println!("1. 变量与类型：cargo run --example 01_variables_and_types");
    println!("2. 控制流：cargo run --example 02_control_flow");
    println!("3. 函数：cargo run --example 03_functions");
    println!("4. 所有权与借用：cargo run --example 04_ownership_and_borrowing");
    println!("5. 字符串与集合：cargo run --example 05_strings_and_collections");
    println!("6. 结构体、枚举与模式匹配：cargo run --example 06_struct_enum_match");
    println!("7. Option 与 Result：cargo run --example 07_option_and_result");
    println!("8. 泛型与 trait：cargo run --example 08_generics_and_traits");
    println!("9. 闭包与迭代器：cargo run --example 09_closures_and_iterators");
    println!("10. 模块与测试：cargo run --example 10_modules_and_tests");
    println!("课程路线见 README.md，速查手册见 rust_basics/rust_basics_notes.md。");
    println!();
    println!("arkworks 基础学习（artworks_basics/）");
    println!("01. 项目入门：cargo run --example 01_arkworks_setup");
    println!("02. 有限域：cargo run --example 02_finite_fields");
    println!("03. 有限域向量与矩阵：cargo run --example 03_field_matrices");
    println!("04. 一元多项式：cargo run --example 04_polynomials");
    println!("05. 插值与消失多项式：cargo run --example 05_interpolation_and_vanishing");
    println!("06. FFT 与 IFFT：cargo run --example 06_fft");
    println!("07. Reed–Solomon 码：cargo run --example 07_reed_solomon");
    println!("08. 多线性扩展：cargo run --example 08_multilinear_extension");
    println!("09. 椭圆曲线群：cargo run --example 09_elliptic_curves");
    println!("10. 多标量乘法：cargo run --example 10_msm");
    println!("11. 双线性配对：cargo run --example 11_pairing");
    println!("12. 规范序列化：cargo run --example 12_serialization");
    println!("课程提纲见 artworks_basics/artworks_basics_notes.md。");
}
