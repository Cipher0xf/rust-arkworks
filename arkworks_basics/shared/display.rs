//! 把域元素按十进制排列，避免直接打印底层大整数表示。
use std::fmt::Display;

pub(crate) fn format_elements<T: Display>(values: &[T]) -> String {
    let items = values.iter().map(ToString::to_string).collect::<Vec<_>>();
    format!("[{}]", items.join(", "))
}
