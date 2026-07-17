// Unsafe Deep Dive - 第2部分：安全前置条件（Safety Preconditions）
// 练习来源：https://google.github.io/comprehensive-rust/zh-CN/safe-unstable.html
//
// 调用 unsafe 函数或方法时，调用者必须保证某些前置条件成立。
// 这些前置条件（preconditions）分为两类：
//   1. 语言级前置条件：如指针非 null、内存对齐等
//   2. 语义级前置条件：如 bool 值只能是 0 或 1，枚举值在有效范围内等
//
// 重要的原则：如果你写了 unsafe 代码，你就有责任文档化所有的前置条件。

pub fn run() {
    println!("--- 安全前置条件练习 ---\n");

    exercise_null_pointer_precondition();
    exercise_alignment_precondition();
    exercise_valid_bool_precondition();
    exercise_own_preconditions();

    println!("--- 安全前置条件练习完成 ---\n");
}

// ============================================================================
// 练习1：空指针前置条件
// ============================================================================
/// 很多 unsafe 函数要求指针参数非 null。
/// 例如 std::ptr::read 要求 ptr 非 null 且对齐。
///
/// 在 Rust 中，裸指针可以为 null：
///   let ptr: *const i32 = std::ptr::null();
///
/// 调用期望非 null 指针的函数时传入 null 会导致未定义行为。
fn exercise_null_pointer_precondition() {
    println!("=== 练习1：空指针前置条件 ===");

    let x = 42;
    let valid_ptr = &x as *const i32;
    let null_ptr: *const i32 = std::ptr::null();

    println!("  有效指针地址: {:p}", valid_ptr);
    println!("  null 指针: {:p}", null_ptr);
    println!("  null 指针是否为 null: {}", null_ptr.is_null());

    // 正确使用：非 null 指针
    unsafe {
        let value = std::ptr::read(valid_ptr);
        println!("  从有效指针读取: {}", value);
    }

    // 检查指针是否有效（在调用前）
    // 注意：即使在 if 分支中，编译器也能检测到 UB
    // 所以我们必须在运行时检查后才调用 unsafe 函数
    if null_ptr.is_null() {
        println!("  正确：跳过了 null 指针的读取操作");
    }

    // 使用 Option<NonNull<T>> 更安全地处理可能为 null 的指针
    use std::ptr::NonNull;
    let non_null: Option<NonNull<i32>> = NonNull::new(valid_ptr as *mut i32);
    let also_null: Option<NonNull<i32>> = NonNull::new(null_ptr as *mut i32);
    println!("  NonNull::new(valid_ptr): {:?}", non_null);
    println!("  NonNull::new(null_ptr):  {:?}", also_null);

    println!();
}

// ============================================================================
// 练习2：内存对齐前置条件
// ============================================================================
/// 许多 unsafe 函数要求指针对齐到特定边界。
/// 例如，读取 i32 要求指针 4 字节对齐。
///
/// 错误的对齐可能导致：
///   - 在某些架构上崩溃（SIGBUS）
///   - 性能下降
///   - 未定义行为

/// 创建一个未对齐的缓冲区，然后在其中放置一个 i32
fn exercise_alignment_precondition() {
    println!("=== 练习2：内存对齐前置条件 ===");

    // 正常情况下，Rust 保证变量正确对齐
    let aligned: i32 = 42;
    let aligned_ptr = &aligned as *const i32;
    println!("  对齐的 i32 地址: {:p} (对齐值: {})", aligned_ptr, aligned_ptr as usize % 4);

    // 使用 align_of 获取类型的对齐要求
    println!("  i32 的对齐要求: {} 字节", std::mem::align_of::<i32>());
    println!("  i64 的对齐要求: {} 字节", std::mem::align_of::<i64>());
    println!("  u8 的对齐要求:  {} 字节", std::mem::align_of::<u8>());

    // 演示：使用对齐分配
    // 在实际代码中，可以使用 alloc::alloc 分配对齐的内存
    use std::alloc::{alloc, Layout};

    // 分配一个对齐到 8 字节的缓冲区
    let layout = Layout::from_size_align(64, 8).unwrap();
    unsafe {
        let buffer = alloc(layout);
        if !buffer.is_null() {
            println!("  分配的缓冲区地址: {:p} (对齐: {})", buffer, buffer as usize % 8);

            // 在缓冲区中写入一个 i32
            let int_ptr = buffer as *mut i32;
            int_ptr.write(42);
            let value = int_ptr.read();
            println!("  从分配的缓冲区读取: {}", value);

            // 释放内存
            std::alloc::dealloc(buffer, layout);
        }
    }

    // 提示：std::ptr::read_unaligned 可以读取未对齐的数据
    // （但性能较低，且仍需要指针指向有效的内存）
    let mut buf = [0u8; 4];
    buf[0] = 42;
    let val = unsafe { std::ptr::read_unaligned(buf.as_ptr() as *const i32) };
    println!("  read_unaligned 读取: {}", val);

    println!();
}

// ============================================================================
// 练习3：有效的 bool 值前置条件
// ============================================================================
/// Rust 中 bool 类型只能是 true (1) 或 false (0)。
/// 通过 unsafe 代码可以创建一个"非法"的 bool 值（如 2），
/// 这会导致未定义行为。
///
/// 标准库中很多函数都假设 bool 值是合法的。

/// 创建一个"非法"的 bool 值（仅用于演示，实际代码中绝对不要这样做）
fn create_invalid_bool() -> bool {
    unsafe { std::mem::transmute::<u8, bool>(2u8) }
}

fn exercise_valid_bool_precondition() {
    println!("=== 练习3：有效的 bool 值前置条件 ===");

    // 正常的 bool 值
    let t = true;
    let f = false;
    println!("  true  as u8: {}", t as u8);
    println!("  false as u8: {}", f as u8);

    // 非法的 bool 值（仅演示）
    let invalid = create_invalid_bool();
    println!("  非法 bool 的位模式: {}", invalid as u8);
    println!("  ⚠️ 这是一个非法的 bool 值，使用它会导致未定义行为");

    // 演示：std::mem::size_of<bool> == 1
    println!("  bool 的大小: {} 字节", std::mem::size_of::<bool>());

    // 标准库中很多函数依赖 bool 的有效性
    // 例如 .filter(|x| *x) 要求 bool 值合法

    // 安全的替代方案：使用枚举代替可能非法的值
    #[derive(Debug)]
    enum Tristate {
        True,
        False,
        Unknown,
    }

    let states = vec![Tristate::True, Tristate::False, Tristate::Unknown];
    let true_count = states.iter().filter(|s| matches!(s, Tristate::True)).count();
    println!("  使用枚举代替非法 bool: True 的数量 = {}", true_count);

    println!("  💡 关键教训：永远不要通过 unsafe 创建非法的 bool 值");

    println!();
}

// ============================================================================
// 练习4：定义自己的前置条件
// ============================================================================
/// 当你编写 unsafe 函数时，必须通过文档（doc comments）清晰地记录
/// 所有的前置条件（# Safety 部分）。
///
/// 这是 Rust 社区的最佳实践，也是 Clippy 会检查的内容。

/// # Safety
///
/// 调用此函数必须满足以下前置条件：
/// - `ptr` 必须指向有效的、已初始化的 `i32` 值
/// - `ptr` 必须满足 `i32` 的对齐要求（4 字节对齐）
/// - `ptr` 必须在调用期间保持有效（不会被释放或移动）
/// - `ptr` 所指向的内存不能在其他地方被并发修改
///
/// # Arguments
///
/// * `ptr` - 指向要加倍的 i32 值的裸指针
///
/// # Returns
///
/// 原始值的两倍。
///
/// # Examples
///
/// ```
/// let val = 21;
/// let ptr = &val as *const i32;
/// let result = unsafe { double_value(ptr) };
/// assert_eq!(result, 42);
/// ```
unsafe fn double_value(ptr: *const i32) -> i32 {
    // 前置条件由调用者保证
    *ptr * 2
}

/// # Safety
///
/// 此函数将 `src` 指向的值写入 `dst` 指向的位置。
///
/// 前置条件：
/// - `src` 必须指向有效的、已初始化的 `T` 值
/// - `dst` 必须指向有效的、可写的内存空间
/// - `src` 和 `dst` 必须满足 `T` 的对齐要求
/// - `src` 和 `dst` 不能重叠
/// - `dst` 指向的内存不能有其他活跃的引用
unsafe fn unsafe_assign<T>(dst: *mut T, src: *const T) {
    std::ptr::copy_nonoverlapping(src, dst, 1);
}

/// 一个带有复杂前置条件的函数示例
///
/// # Safety
///
/// 调用者必须保证：
///
/// 1. `slice_ptr` 指向的数组至少包含 `len` 个元素
/// 2. `slice_ptr` 到 `slice_ptr + len` 的内存是连续且有效的
/// 3. 在函数调用期间，这些内存不会被修改
/// 4. `index` 小于 `len`
unsafe fn unsafe_slice_get(slice_ptr: *const i32, len: usize, index: usize) -> i32 {
    // 前置条件 4 由调用者保证
    assert!(index < len, "index 必须小于 len（这是安全检查，不是 unsafe 的替代品）");
    // 前置条件 1-3 由调用者保证
    *slice_ptr.add(index)
}

fn exercise_own_preconditions() {
    println!("=== 练习4：定义自己的前置条件 ===");

    // 使用 double_value
    let val = 21;
    let ptr = &val as *const i32;
    // 我们满足所有前置条件：
    // - ptr 指向有效的 i32 ✓
    // - ptr 正确对齐 ✓
    // - ptr 在使用期间有效 ✓
    // - 没有并发修改 ✓
    let result = unsafe { double_value(ptr) };
    println!("  double_value(21) = {}", result);

    // 使用 unsafe_assign
    let mut target: i32 = 0;
    let source: i32 = 42;
    unsafe {
        unsafe_assign(&mut target as *mut i32, &source as *const i32);
    }
    println!("  unsafe_assign 后 target = {}", target);

    // 使用 unsafe_slice_get
    let numbers = [10, 20, 30, 40, 50];
    let ptr = numbers.as_ptr();
    unsafe {
        for i in 0..numbers.len() {
            let val = unsafe_slice_get(ptr, numbers.len(), i);
            print!("  numbers[{}] = {} ", i, val);
        }
    }
    println!();

    // 演示 # Safety 文档的重要性
    println!("  📝 关键原则：");
    println!("    1. 每个 unsafe fn 都应该有 # Safety 文档");
    println!("    2. 每个 unsafe 块都应该有注释说明为什么它是安全的");
    println!("    3. 前置条件应该尽可能严格和清晰");

    println!();
}

// ============================================================================
// 测试
// ============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_null_pointer_check() {
        let null: *const i32 = std::ptr::null();
        assert!(null.is_null());

        let val = 42;
        let valid = &val as *const i32;
        assert!(!valid.is_null());
    }

    #[test]
    fn test_double_value() {
        let val = 10;
        let ptr = &val as *const i32;
        assert_eq!(unsafe { double_value(ptr) }, 20);
    }

    #[test]
    fn test_unsafe_assign() {
        let mut dst: i32 = 0;
        let src: i32 = 99;
        unsafe {
            unsafe_assign(&mut dst as *mut i32, &src as *const i32);
        }
        assert_eq!(dst, 99);
    }

    #[test]
    fn test_unsafe_slice_get() {
        let arr = [1, 2, 3, 4, 5];
        let ptr = arr.as_ptr();
        unsafe {
            assert_eq!(unsafe_slice_get(ptr, arr.len(), 0), 1);
            assert_eq!(unsafe_slice_get(ptr, arr.len(), 4), 5);
        }
    }

    #[test]
    fn test_alignment_of() {
        assert!(std::mem::align_of::<i32>() >= 4);
        assert!(std::mem::align_of::<u8>() == 1);
    }
}
