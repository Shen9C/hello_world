// Unsafe Deep Dive - 第1部分：Unsafe Rust 入门
// 练习来源：https://google.github.io/comprehensive-rust/zh-CN/safe-unstable.html
//
// Unsafe Rust 允许你做一些安全 Rust 不允许做的事情，但你需要手动保证安全。
// unsafe 关键字不会关闭借用检查器或 Rust 的其他安全检查，
// 它只是解锁了以下五个额外的能力：
//   1. 解引用裸指针
//   2. 调用 unsafe 函数或方法
//   3. 访问或修改可变静态变量
//   4. 实现 unsafe trait
//   5. 访问 union 的字段

pub fn run() {
    println!("--- Unsafe Rust 入门练习 ---\n");

    exercise_raw_pointers();
    exercise_unsafe_functions();
    exercise_unsafe_traits();
    exercise_mutable_static();
    exercise_unions();

    println!("--- Unsafe Rust 入门练习完成 ---\n");
}

// ============================================================================
// 练习1：解引用裸指针
// ============================================================================
/// 裸指针（Raw Pointer）有两种：
///   - *const T：不可变裸指针
///   - *mut T：可变裸指针
///
/// 创建裸指针是安全的，但解引用裸指针是 unsafe 的。
/// 裸指针：
///   - 允许为 null 或悬垂
///   - 不保证指向有效内存
///   - 不实现自动清理
///   - 允许别名（aliasing）
fn exercise_raw_pointers() {
    println!("=== 练习1：解引用裸指针 ===");

    // 从引用创建裸指针（这是安全的，不需要 unsafe）
    let mut x = 42;
    let r1 = &x as *const i32;      // 不可变裸指针
    let r2 = &mut x as *mut i32;    // 可变裸指针

    println!("  r1 指向的值（解引用前）");
    println!("  r1 地址: {:p}", r1);
    println!("  r2 地址: {:p}", r2);

    // 解引用裸指针需要 unsafe 块
    unsafe {
        println!("  *r1 = {}", *r1);  // 读取
        *r2 = 100;                     // 写入
        println!("  *r1 = {}（修改后）", *r1);
    }

    println!("  x = {}（通过 r2 修改后）", x);

    // 裸指针可以进行指针算术
    let arr = [10, 20, 30, 40, 50];
    let ptr = arr.as_ptr();
    unsafe {
        // 使用 add 进行指针偏移
        println!("  arr[0] via ptr: {}", *ptr);
        println!("  arr[2] via ptr.add(2): {}", *ptr.add(2));
        println!("  arr[4] via ptr.add(4): {}", *ptr.add(4));
    }

    // 从整数创建裸指针（极度危险，仅演示）
    let address = 0x012345usize;
    let _wild_ptr = address as *const i32;
    println!("  创建了一个悬垂指针（不安全，仅演示）");

    println!();
}

// ============================================================================
// 练习2：unsafe 函数
// ============================================================================
/// 将函数标记为 unsafe 意味着调用者必须满足某些前置条件（preconditions）
/// 才能安全调用此函数。
///
/// 在函数签名中用 `unsafe fn` 声明：
///   unsafe fn dangerous_operation() { ... }
///
/// 调用时必须在 unsafe 块中：
///   unsafe { dangerous_operation(); }
unsafe fn unsafe_add(a: i32, b: i32) -> i32 {
    // 这个函数本身没有真正的 unsafe 操作，
    // 但标记为 unsafe 是为了演示语法
    a + b
}

/// 一个更实际的例子：从原始指针读取值
/// 前置条件：ptr 必须指向有效的、已初始化的 i32
unsafe fn read_from_raw_ptr(ptr: *const i32) -> i32 {
    *ptr
}

/// 使用 std::ptr::read 从裸指针读取值（会复制数据）
/// 这是一个 unsafe 函数，因为如果 ptr 无效则未定义行为
unsafe fn unsafe_copy_value(ptr: *const i32) -> i32 {
    std::ptr::read(ptr)
}

fn exercise_unsafe_functions() {
    println!("=== 练习2：unsafe 函数 ===");

    let x = 42;
    let y = 58;

    // 调用 unsafe 函数必须在 unsafe 块中
    let result = unsafe { unsafe_add(x, y) };
    println!("  unsafe_add({}, {}) = {}", x, y, result);

    // 使用裸指针的 unsafe 函数
    let a = 100;
    let ptr = &a as *const i32;
    let value = unsafe { read_from_raw_ptr(ptr) };
    println!("  从裸指针读取的值: {}", value);

    // 使用 std::ptr::read
    let b = 200;
    let ptr = &b as *const i32;
    let value = unsafe { unsafe_copy_value(ptr) };
    println!("  unsafe_copy_value 读取的值: {}", value);
    // 注意：即使 b 已经被消耗，ptr 仍然有效（因为 ptr 只是地址）
    // 但 b 本身没有被消耗，因为我们使用了裸指针而非引用

    println!();
}

// ============================================================================
// 练习3：unsafe trait
// ============================================================================
/// 当一个 trait 的实现可能需要维护编译器无法自动验证的不变量时，
/// 需要将其标记为 unsafe trait。
///
/// 例如 Send 和 Sync trait 就是 unsafe trait，
/// 因为实现它们需要保证类型可以安全地在线程间传递/共享。

/// 一个示例 unsafe trait
/// # Safety
/// 实现此 trait 的类型必须保证 value 字段始终在 0..100 范围内
unsafe trait BoundedValue {
    fn value(&self) -> i32;
    fn new(v: i32) -> Self;
}

/// 实现 unsafe trait 也需要 unsafe impl
struct Percentage {
    value: i32,
}

unsafe impl BoundedValue for Percentage {
    fn value(&self) -> i32 {
        self.value
    }

    fn new(v: i32) -> Self {
        // 前置条件调用者需要保证 v 在 0..100 范围内
        Percentage { value: v }
    }
}

fn exercise_unsafe_traits() {
    println!("=== 练习3：unsafe trait ===");

    // 创建一个安全的 Percentage 值
    let p = Percentage::new(75);
    println!("  Percentage 值: {}", p.value());

    // 演示 unsafe trait 的约束意图
    // （我们这里是正确使用的，但如果传入超出范围的值就不安全了）
    let p2 = Percentage::new(0);
    let p3 = Percentage::new(99);
    println!("  Percentage 最小值: {}", p2.value());
    println!("  Percentage 最大值: {}", p3.value());

    // 注意：标准库中的 Send 和 Sync 是 unsafe trait 的实际例子
    // 编译器会自动为合适的类型实现它们
    // 但手动实现需要 unsafe impl：
    // unsafe impl Send for MyType {}
    // unsafe impl Sync for MyType {}

    println!("  （Send 和 Sync 是 unsafe trait 的实际例子）");

    println!();
}

// ============================================================================
// 练习4：可变静态变量
// ============================================================================
/// 静态变量（static）有一个固定地址，生命周期与整个程序相同。
/// 可变静态变量（static mut）可以被修改，但访问它需要 unsafe。
///
/// 因为可变静态变量没有借用检查器保护，多个线程可以同时访问，
/// 所以访问它们是 unsafe 的。
///
/// ⚠️ 在多线程环境中使用 static mut 极度危险，建议使用原子类型或 Mutex。

static mut COUNTER: u32 = 0;

/// 增加全局计数器（unsafe，因为访问 static mut）
unsafe fn increment_counter() {
    COUNTER += 1;
}

/// 获取全局计数器
unsafe fn get_counter() -> u32 {
    COUNTER
}

// 更好的做法：使用原子类型
use std::sync::atomic::{AtomicU32, Ordering};

static ATOMIC_COUNTER: AtomicU32 = AtomicU32::new(0);

fn exercise_mutable_static() {
    println!("=== 练习4：可变静态变量 ===");

    // 访问 static mut 需要 unsafe 块
    unsafe {
        increment_counter();
        increment_counter();
        increment_counter();
        println!("  COUNTER (unsafe static mut): {}", get_counter());
    }

    // 推荐做法：使用原子类型（线程安全）
    ATOMIC_COUNTER.fetch_add(1, Ordering::SeqCst);
    ATOMIC_COUNTER.fetch_add(1, Ordering::SeqCst);
    ATOMIC_COUNTER.fetch_add(1, Ordering::SeqCst);
    println!(
        "  ATOMIC_COUNTER (推荐方式): {}",
        ATOMIC_COUNTER.load(Ordering::SeqCst)
    );

    // 还可以使用 thread_local! 来避免 static mut
    use std::cell::RefCell;
    thread_local! {
        static LOCAL_COUNTER: RefCell<u32> = RefCell::new(0);
    }
    LOCAL_COUNTER.with(|c| {
        *c.borrow_mut() += 1;
        *c.borrow_mut() += 1;
        println!("  LOCAL_COUNTER (thread_local): {}", c.borrow());
    });

    println!();
}

// ============================================================================
// 练习5：Union
// ============================================================================
/// Union 类似于 struct，但在任何时间点只有一个字段是有效的。
/// 访问 union 的字段需要 unsafe，因为编译器无法知道哪个字段当前有效。
///
/// Union 主要用于与 C 代码交互（FFI），在纯 Rust 中很少使用。

#[repr(C)]
union IntOrFloat {
    i: i32,
    f: f32,
}

/// 解释 i32 的位模式作为 f32
fn i32_to_f32_bits(x: i32) -> f32 {
    let union = IntOrFloat { i: x };
    unsafe { union.f }
}

/// 解释 f32 的位模式作为 i32
fn f32_to_i32_bits(x: f32) -> i32 {
    let union = IntOrFloat { f: x };
    unsafe { union.i }
}

/// 使用 union 进行类型双关（Type Punning）
fn exercise_unions() {
    println!("=== 练习5：Union ===");

    // 正确设置 union 的一个字段
    let u = IntOrFloat { i: 42 };
    // 读取同一字段是安全的（因为我们知道设置了 i）
    println!("  IntOrFloat.i = {}", unsafe { u.i });

    // 读取不同字段（类型双关）
    let u2 = IntOrFloat { f: 3.14 };
    println!("  IntOrFloat.f = {}", unsafe { u2.f });
    println!("  IntOrFloat.f 的位模式作为 i32: {}", unsafe { u2.i });

    // 实用示例：浮点数位操作
    let bits = f32_to_i32_bits(1.0f32);
    println!("  1.0f32 的位模式: 0x{:08X}", bits);

    let val = i32_to_f32_bits(0x3F800000u32 as i32);
    println!("  0x3F800000 作为 f32: {}", val);

    // 使用 to_bits 进行位转换（安全方式，推荐）
    let x: f32 = 2.0;
    let y: u32 = x.to_bits();
    println!("  f32::to_bits(2.0f32) = 0x{:08X}", y);

    println!("  ⚠️ Union 主要用于 FFI，纯 Rust 中请优先使用 enum");

    println!();
}

// ============================================================================
// 测试
// ============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_raw_pointer_read_write() {
        let mut x = 10;
        let ptr = &mut x as *mut i32;
        unsafe {
            assert_eq!(*ptr, 10);
            *ptr = 20;
            assert_eq!(*ptr, 20);
        }
        assert_eq!(x, 20);
    }

    #[test]
    fn test_pointer_arithmetic() {
        let arr = [10, 20, 30, 40, 50];
        let ptr = arr.as_ptr();
        unsafe {
            assert_eq!(*ptr.add(0), 10);
            assert_eq!(*ptr.add(2), 30);
            assert_eq!(*ptr.add(4), 50);
        }
    }

    #[test]
    fn test_unsafe_add() {
        assert_eq!(unsafe { unsafe_add(3, 4) }, 7);
    }

    #[test]
    fn test_unsafe_read_ptr() {
        let val = 42;
        let ptr = &val as *const i32;
        assert_eq!(unsafe { read_from_raw_ptr(ptr) }, 42);
    }

    #[test]
    fn test_percentage_trait() {
        let p = Percentage::new(50);
        assert_eq!(p.value(), 50);
    }

    #[test]
    fn test_atomic_counter() {
        ATOMIC_COUNTER.store(0, Ordering::SeqCst);
        ATOMIC_COUNTER.fetch_add(5, Ordering::SeqCst);
        assert_eq!(ATOMIC_COUNTER.load(Ordering::SeqCst), 5);
    }

    #[test]
    fn test_int_or_float_union() {
        assert_eq!(i32_to_f32_bits(0x3F800000u32 as i32), 1.0f32);
        assert_eq!(f32_to_i32_bits(1.0f32), 0x3F800000u32 as i32);
    }
}
