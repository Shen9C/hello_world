// Unsafe Deep Dive - 第3部分：内存生命周期与初始化
// 练习来源：https://google.github.io/comprehensive-rust/zh-CN/
//
// 在 unsafe Rust 中，你需要手动管理内存的初始化和销毁。
// 使用未初始化的内存会导致未定义行为。
//
// MaybeUninit<T> 是 Rust 提供的一个特殊类型，用于安全地处理
// 可能未初始化的内存。它是构建容器和底层数据结构的关键工具。

use std::mem::MaybeUninit;

pub fn run() {
    println!("--- 内存生命周期与初始化练习 ---\n");

    exercise_maybe_uninit_basics();
    exercise_maybe_uninit_array();
    exercise_memory_initialization();
    exercise_partial_initialization();

    println!("--- 内存生命周期与初始化练习完成 ---\n");
}

// ============================================================================
// 练习1：MaybeUninit 基础
// ============================================================================
/// MaybeUninit<T> 表示一个可能未初始化的 T 类型的值。
///
/// 为什么需要 MaybeUninit？
/// - Rust 编译器要求所有变量在使用前必须初始化
/// - 但有些情况下我们想延迟初始化（如数组、容器等）
/// - MaybeUninit 让我们安全地操作未初始化的内存
///
/// MaybeUninit<T> 的大小与 T 相同，但：
/// - 不会运行 T 的构造函数
/// - 不会运行 T 的析构函数（除非你手动处理）
/// - 读取未初始化的 MaybeUninit 是 unsafe 的

fn exercise_maybe_uninit_basics() {
    println!("=== 练习1：MaybeUninit 基础 ===");

    // 创建一个未初始化的 MaybeUninit<i32>
    let mut x: MaybeUninit<i32> = MaybeUninit::uninit();
    println!("  MaybeUninit<i32> 已创建（未初始化）");
    println!("  大小: {} 字节", std::mem::size_of::<MaybeUninit<i32>>());
    println!("  对齐: {} 字节", std::mem::align_of::<MaybeUninit<i32>>());

    // 写入值（这是安全的，因为写入不会读取旧值）
    unsafe {
        x.as_mut_ptr().write(42);
    }
    println!("  已写入值 42");

    // 读取值（unsafe，因为必须确保已初始化）
    let value = unsafe { x.assume_init() };
    println!("  读取的值: {}", value);

    // 使用 MaybeUninit::new 创建已初始化的 MaybeUninit
    let y = MaybeUninit::new(String::from("hello"));
    // 假设初始化并取值
    let s = unsafe { y.assume_init() };
    println!("  MaybeUninit::new 创建的字符串: {}", s);

    // 使用 ptr::write 来初始化
    let mut z: MaybeUninit<f64> = MaybeUninit::uninit();
    unsafe {
        std::ptr::write(z.as_mut_ptr(), 3.14159);
    }
    let pi = unsafe { z.assume_init() };
    println!("  初始化的 f64 值: {:.5}", pi);

    println!();
}

// ============================================================================
// 练习2：MaybeUninit 数组
// ============================================================================
/// 在实际代码中，MaybeUninit 最常用于构建数组或容器。
/// 例如，创建一个未初始化的大数组，然后逐个初始化元素。

fn exercise_maybe_uninit_array() {
    println!("=== 练习2：MaybeUninit 数组 ===");

    // 创建一个未初始化的 5 元素数组
    let mut arr: [MaybeUninit<i32>; 5] = unsafe {
        MaybeUninit::uninit().assume_init()
    };
    // 注意：上面的 assume_init() 是安全的，因为 MaybeUninit 本身
    // 不需要初始化（它是零大小类型的包装）

    // 逐个初始化数组元素
    for (i, elem) in arr.iter_mut().enumerate() {
        unsafe {
            elem.as_mut_ptr().write((i + 1) as i32 * 10);
        }
    }

    // 读取数组
    let initialized: Vec<i32> = unsafe {
        arr.iter()
            .map(|x| x.assume_init_read())
            .collect()
    };
    println!("  初始化后的数组: {:?}", initialized);

    // 使用 MaybeUninit 数组模拟一个固定大小的缓冲区
    struct Buffer {
        data: [MaybeUninit<u8>; 256],
        len: usize,
    }

    impl Buffer {
        fn new() -> Self {
            Buffer {
                // 安全地创建未初始化数组
                data: unsafe { MaybeUninit::uninit().assume_init() },
                len: 0,
            }
        }

        fn push(&mut self, byte: u8) -> bool {
            if self.len >= 256 {
                return false;
            }
            unsafe {
                self.data[self.len].as_mut_ptr().write(byte);
            }
            self.len += 1;
            true
        }

        fn as_slice(&self) -> &[u8] {
            unsafe {
                std::slice::from_raw_parts(
                    self.data.as_ptr() as *const u8,
                    self.len,
                )
            }
        }
    }

    let mut buf = Buffer::new();
    for b in b"Hello, MaybeUninit!" {
        buf.push(*b);
    }
    println!("  Buffer 内容: {:?}", String::from_utf8_lossy(buf.as_slice()));

    println!();
}

// ============================================================================
// 练习3：内存初始化的正确方式
// ============================================================================
/// 有几种正确的方式来初始化内存：
/// 1. MaybeUninit::uninit() + write
/// 2. MaybeUninit::new()（直接初始化）
/// 3. vec![value; count]（集合初始化）
/// 4. 使用默认值：Default::default()

fn exercise_memory_initialization() {
    println!("=== 练习3：内存初始化的正确方式 ===");

    // 方式1：MaybeUninit::uninit() + 手动写入
    let mut a: MaybeUninit<[i32; 4]> = MaybeUninit::uninit();
    unsafe {
        let ptr = a.as_mut_ptr() as *mut i32;
        for i in 0..4 {
            ptr.add(i).write(i as i32 * 100);
        }
    }
    let a = unsafe { a.assume_init() };
    println!("  方式1 (uninit + write): {:?}", a);

    // 方式2：MaybeUninit::new() 直接初始化
    let b = MaybeUninit::new([1, 2, 3, 4]);
    let b = unsafe { b.assume_init() };
    println!("  方式2 (MaybeUninit::new): {:?}", b);

    // 方式3：直接初始化
    let c = [0; 4];
    println!("  方式3 (直接初始化): {:?}", c);

    // 方式4：使用 Default trait
    let d: Vec<i32> = Vec::with_capacity(4);
    println!("  方式4 (with_capacity): len={}, cap={}", d.len(), d.capacity());

    // 演示：使用 ptr::write 初始化
    let mut values: [MaybeUninit<String>; 3] = unsafe {
        MaybeUninit::uninit().assume_init()
    };
    for (i, val) in values.iter_mut().enumerate() {
        let s = format!("item_{}", i);
        unsafe {
            val.as_mut_ptr().write(s);
        }
    }
    let values: Vec<String> = unsafe {
        values.iter().map(|v| v.assume_init_read()).collect()
    };
    println!("  ptr::write 初始化: {:?}", values);

    println!();
}

// ============================================================================
// 练习4：部分初始化陷阱
// ============================================================================
/// 在部分初始化的结构体中，如果发生 panic 或提前返回，
/// 已初始化的字段可能不会被正确清理，导致内存泄漏。
///
/// 这就是为什么 Rust 默认不支持部分初始化的原因。
/// 使用 MaybeUninit 可以安全地处理这种情况。

/// 演示安全的部分初始化方式
/// 使用 Option 来表示可能未初始化的字段
#[derive(Debug)]
struct SafePartialInit {
    x: Option<f64>,
    y: Option<f64>,
    label: Option<String>,
}

impl SafePartialInit {
    fn new() -> Self {
        SafePartialInit {
            x: None,
            y: None,
            label: None,
        }
    }

    fn with_x(mut self, x: f64) -> Self {
        self.x = Some(x);
        self
    }

    fn with_y(mut self, y: f64) -> Self {
        self.y = Some(y);
        self
    }

    fn with_label(mut self, label: &str) -> Self {
        self.label = Some(label.to_string());
        self
    }

    /// 验证所有字段都已初始化
    fn complete(&self) -> bool {
        self.x.is_some() && self.y.is_some() && self.label.is_some()
    }
}

/// 演示使用 MaybeUninit 进行手动部分初始化
/// 这是一种底层技术，需要格外小心
fn exercise_partial_initialization() {
    println!("=== 练习4：部分初始化陷阱 ===");

    // 使用 Option 的安全方式
    let point = SafePartialInit::new()
        .with_x(1.0)
        .with_y(2.0)
        .with_label("origin");
    println!("  安全的部分初始化: {:?}", point);
    println!("  是否完整: {}", point.complete());

    // 部分初始化的点（缺少 label）
    let partial = SafePartialInit::new()
        .with_x(3.0)
        .with_y(4.0);
    println!("  部分初始化: {:?}", partial);
    println!("  是否完整: {}", partial.complete());

    // 使用 MaybeUninit 模拟部分初始化的结构体
    struct ManualPoint {
        x: MaybeUninit<f64>,
        y: MaybeUninit<f64>,
        initialized: [bool; 2],
    }

    impl ManualPoint {
        fn new() -> Self {
            ManualPoint {
                x: MaybeUninit::uninit(),
                y: MaybeUninit::uninit(),
                initialized: [false; 2],
            }
        }

        fn set_x(&mut self, val: f64) {
            unsafe { self.x.as_mut_ptr().write(val); }
            self.initialized[0] = true;
        }

        fn set_y(&mut self, val: f64) {
            unsafe { self.y.as_mut_ptr().write(val); }
            self.initialized[1] = true;
        }

        fn get_x(&self) -> Option<f64> {
            if self.initialized[0] {
                Some(unsafe { self.x.assume_init_read() })
            } else {
                None
            }
        }

        fn get_y(&self) -> Option<f64> {
            if self.initialized[1] {
                Some(unsafe { self.y.assume_init_read() })
            } else {
                None
            }
        }
    }

    let mut manual = ManualPoint::new();
    manual.set_x(10.0);
    // 注意：y 尚未初始化！
    println!("  手动部分初始化 - x: {:?}", manual.get_x());
    println!("  手动部分初始化 - y: {:?}", manual.get_y());

    manual.set_y(20.0);
    println!("  设置 y 后 - x: {:?}", manual.get_x());
    println!("  设置 y 后 - y: {:?}", manual.get_y());

    // 演示 Drop 的重要性
    println!();
    println!("  💡 关键教训：");
    println!("    1. 部分初始化需要额外的状态跟踪");
    println!("    2. 使用 Option 比 MaybeUninit 更安全");
    println!("    3. MaybeUninit 不会自动运行 Drop，必须手动处理");
    println!("    4. 在析构时，只清理已初始化的字段");

    println!();
}

// ============================================================================
// 测试
// ============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_maybe_uninit_basics() {
        let mut x: MaybeUninit<i32> = MaybeUninit::uninit();
        unsafe { x.as_mut_ptr().write(42); }
        assert_eq!(unsafe { x.assume_init() }, 42);
    }

    #[test]
    fn test_maybe_uninit_array() {
        let mut arr: [MaybeUninit<i32>; 3] = unsafe {
            MaybeUninit::uninit().assume_init()
        };
        for (i, elem) in arr.iter_mut().enumerate() {
            unsafe { elem.as_mut_ptr().write(i as i32 + 1); }
        }
        let result: Vec<i32> = unsafe {
            arr.iter().map(|x| x.assume_init_read()).collect()
        };
        assert_eq!(result, vec![1, 2, 3]);
    }

    #[test]
    fn test_buffer() {
        struct Buffer {
            data: [MaybeUninit<u8>; 16],
            len: usize,
        }
        impl Buffer {
            fn new() -> Self {
                Buffer { data: unsafe { MaybeUninit::uninit().assume_init() }, len: 0 }
            }
            fn push(&mut self, byte: u8) {
                unsafe { self.data[self.len].as_mut_ptr().write(byte); }
                self.len += 1;
            }
            fn as_slice(&self) -> &[u8] {
                unsafe { std::slice::from_raw_parts(self.data.as_ptr() as *const u8, self.len) }
            }
        }
        let mut buf = Buffer::new();
        buf.push(b'A');
        buf.push(b'B');
        buf.push(b'C');
        assert_eq!(buf.as_slice(), b"ABC");
    }

    #[test]
    fn test_safe_partial_init() {
        let p = SafePartialInit::new().with_x(1.0);
        assert!(!p.complete());
        let p = p.with_y(2.0).with_label("test");
        assert!(p.complete());
    }

    #[test]
    fn test_manual_partial_init() {
        struct ManualPoint {
            x: MaybeUninit<f64>,
            initialized: bool,
        }
        let mut p = ManualPoint { x: MaybeUninit::uninit(), initialized: false };
        assert!(!p.initialized);
        unsafe { p.x.as_mut_ptr().write(42.0); }
        p.initialized = true;
        assert!(p.initialized);
        assert_eq!(unsafe { p.x.assume_init_read() }, 42.0);
    }
}
