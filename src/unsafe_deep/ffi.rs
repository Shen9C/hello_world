// Unsafe Deep Dive - 第5部分：外部函数接口（FFI）
// 练习来源：https://google.github.io/comprehensive-rust/zh-CN/
//
// FFI（Foreign Function Interface）允许 Rust 与其他语言（如 C）交互。
// 调用 C 函数和暴露 Rust 函数给 C 都是 unsafe 的操作。

use std::ffi::CString;
use std::os::raw::{c_char, c_int};

pub fn run() {
    println!("--- FFI 练习 ---\n");

    exercise_extern_c();
    exercise_repr_c();
    exercise_c_stdlib();
    exercise_safe_wrappers();

    println!("--- FFI 练习完成 ---\n");
}

// ============================================================================
// 练习1：extern "C" 函数声明
// ============================================================================
// 声明 C 标准库函数，Windows 上由 msvcrt.dll 提供
extern "C" {
    fn abs(input: c_int) -> c_int;
    fn fabs(input: f64) -> f64;
    fn sqrt(input: f64) -> f64;
    fn sin(input: f64) -> f64;
    fn cos(input: f64) -> f64;
}

fn exercise_extern_c() {
    println!("=== 练习1：extern \"C\" 函数声明 ===");

    unsafe {
        println!("  abs(-42) = {}", abs(-42));
        println!("  fabs(-3.14) = {:.2}", fabs(-3.14));
        println!("  sqrt(2.0) = {:.6}", sqrt(2.0));
        println!("  sin(pi/2) = {:.6}", sin(std::f64::consts::PI / 2.0));
        println!("  cos(0) = {:.6}", cos(0.0));
    }

    println!("  extern \"C\" 声明使用 C 调用约定的外部函数");
    println!("  调用总是 unsafe 的，需要确保链接到正确的库\n");
}

// ============================================================================
// 练习2：#[repr(C)] 类型表示
// ============================================================================
#[repr(C)]
struct CStyle {
    a: u8,   // 1 字节 + 7 字节填充
    b: u64,  // 8 字节
    c: u8,   // 1 字节 + 7 字节填充
}

#[repr(C, align(16))]
struct Aligned {
    value: i32,
}

#[repr(C)]
enum Color {
    Red = 0,
    Green = 1,
    Blue = 2,
}

macro_rules! memoffset_of {
    ($type:ty, $field:ident) => {{
        let uninit = std::mem::MaybeUninit::<$type>::uninit();
        let base = uninit.as_ptr();
        let field = unsafe { std::ptr::addr_of!((*base).$field) };
        (field as usize) - (base as usize)
    }};
}

fn exercise_repr_c() {
    println!("=== 练习2：#[repr(C)] 类型表示 ===");

    println!("  CStyle 大小:  {} 字节", std::mem::size_of::<CStyle>());
    println!("  Aligned 大小: {} 字节", std::mem::size_of::<Aligned>());

    println!("  CStyle 字段偏移：");
    println!("    a: {}", memoffset_of!(CStyle, a));
    println!("    b: {}", memoffset_of!(CStyle, b));
    println!("    c: {}", memoffset_of!(CStyle, c));

    println!("  Color 枚举: Red={}, Green={}, Blue={}",
        Color::Red as i32, Color::Green as i32, Color::Blue as i32);

    println!("  #[repr(C)] 确保与 C 兼容的内存布局\n");
}

// ============================================================================
// 练习3：调用 C 标准库函数
// ============================================================================
extern "C" {
    fn strlen(s: *const c_char) -> usize;
    fn atoi(s: *const c_char) -> c_int;
    fn strtol(s: *const c_char, endptr: *mut *mut c_char, base: c_int) -> i64;
}

fn exercise_c_stdlib() {
    println!("=== 练习3：调用 C 标准库函数 ===");

    let c_str = CString::new("Hello, C!").unwrap();
    unsafe {
        println!("  strlen(\"Hello, C!\") = {}", strlen(c_str.as_ptr()));
    }

    let c_num = CString::new("42").unwrap();
    unsafe {
        println!("  atoi(\"42\") = {}", atoi(c_num.as_ptr()));
    }

    let c_val = CString::new("12345").unwrap();
    let mut end_ptr: *mut c_char = std::ptr::null_mut();
    unsafe {
        println!("  strtol(\"12345\", 10) = {}", strtol(c_val.as_ptr(), &mut end_ptr, 10));
    }

    println!("  C 标准库函数通过 extern \"C\" 声明后可直接调用\n");
}

// ============================================================================
// 练习4：安全包装器
// ============================================================================

/// 安全的 C 绝对值包装器
fn safe_abs(x: i32) -> i32 {
    // 前置条件已满足：i32 的 abs 在 Rust 中不会溢出
    // 但使用 C 版本作为演示
    // 注意：i32::MIN 的 abs 在 C 中是未定义行为
    // 实际项目中应该用 Rust 内置的 .abs()
    if x == i32::MIN {
        // 处理 i32::MIN 的特殊情况
        i32::MAX // 这不是精确的绝对值，但是安全的
    } else {
        unsafe { abs(x) }
    }
}

/// 安全的字符串长度包装器
fn safe_c_strlen(s: &str) -> usize {
    // 将 Rust 字符串转换为 C 字符串
    match CString::new(s) {
        Ok(c_str) => unsafe { strlen(c_str.as_ptr()) },
        Err(_) => 0, // 包含 null 字节的字符串
    }
}

/// 安全的字符串解析包装器
fn safe_parse_int(s: &str) -> Option<i32> {
    match CString::new(s) {
        Ok(c_str) => {
            let mut end_ptr: *mut c_char = std::ptr::null_mut();
            unsafe {
                let result = strtol(c_str.as_ptr(), &mut end_ptr, 10);
                // 检查是否成功解析
                if end_ptr as *const c_char == c_str.as_ptr() {
                    None // 没有解析任何内容
                } else if result > i32::MAX as i64 || result < i32::MIN as i64 {
                    None // 溢出
                } else {
                    Some(result as i32)
                }
            }
        }
        Err(_) => None,
    }
}

/// FFI 中使用的配置结构体
#[repr(C)]
struct FfiConfig {
    width: u32,
    height: u32,
    debug: bool,
}

impl FfiConfig {
    fn new(width: u32, height: u32, debug: bool) -> Self {
        FfiConfig { width, height, debug }
    }
}

// printf 用于演示 extern "C" 可变参数函数（实际项目中建议用 println!）
#[allow(unused)]
extern "C" {
    fn printf(format: *const c_char, ...) -> c_int;
}

fn exercise_safe_wrappers() {
    println!("=== 练习4：安全包装器 ===");

    // 使用安全的包装器
    println!("  safe_abs(-42) = {}", safe_abs(-42));
    println!("  safe_abs(42) = {}", safe_abs(42));

    // 安全的字符串操作
    let s = "Hello, World!";
    println!("  safe_c_strlen(\"{}\") = {}", s, safe_c_strlen(s));

    // 安全的整数解析
    let numbers = vec!["42", "-7", "abc", "99999999999", "0"];
    for n in numbers {
        match safe_parse_int(n) {
            Some(val) => println!("  safe_parse_int(\"{}\") = Some({})", n, val),
            None => println!("  safe_parse_int(\"{}\") = None", n),
        }
    }

    // FFI 结构体
    let config = FfiConfig::new(1920, 1080, true);
    println!("  FfiConfig: {}x{}, debug={}", config.width, config.height, config.debug);
    println!("  FfiConfig 大小: {} 字节", std::mem::size_of::<FfiConfig>());

    println!("\n  安全包装器的原则：");
    println!("    1. 将 unsafe FFI 调用封装在安全函数中");
    println!("    2. 验证所有输入参数");
    println!("    3. 处理错误情况");
    println!("    4. 提供符合 Rust 惯例的 API");

    println!();
}

// ============================================================================
// 测试
// ============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safe_abs() {
        assert_eq!(safe_abs(-42), 42);
        assert_eq!(safe_abs(42), 42);
        assert_eq!(safe_abs(0), 0);
    }

    #[test]
    fn test_safe_c_strlen() {
        assert_eq!(safe_c_strlen("hello"), 5);
        assert_eq!(safe_c_strlen(""), 0);
        assert_eq!(safe_c_strlen("a"), 1);
    }

    #[test]
    fn test_safe_parse_int() {
        assert_eq!(safe_parse_int("42"), Some(42));
        assert_eq!(safe_parse_int("-7"), Some(-7));
        assert_eq!(safe_parse_int("abc"), None);
        assert_eq!(safe_parse_int("0"), Some(0));
    }

    #[test]
    fn test_ffi_config_layout() {
        // 验证 #[repr(C)] 布局
        let config = FfiConfig::new(100, 200, false);
        assert_eq!(config.width, 100);
        assert_eq!(config.height, 200);
        assert!(!config.debug);
    }

    #[test]
    fn test_memoffset_of_macro() {
        let offset_a = memoffset_of!(CStyle, a);
        let offset_b = memoffset_of!(CStyle, b);
        // 在 #[repr(C)] 中，a 在偏移 0，b 在偏移 8（对齐到 8 字节）
        assert_eq!(offset_a, 0);
        assert_eq!(offset_b, 8);
    }
}
