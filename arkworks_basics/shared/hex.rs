//! 每字节用两位小写十六进制表示，保留前导零，便于核对公开测试向量。
use std::fmt::Write;

pub(crate) fn to_hex(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(text, "{byte:02x}").expect("写入 String 不会失败");
    }
    text
}
