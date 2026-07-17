# Unsafe Deep Dive 深入教程

> 基于 [Comprehensive Rust](https://google.github.io/comprehensive-rust/zh-CN/) 课程的 Unsafe Rust 深度学习指南

---

## 目录

1. [Unsafe Rust 入门](#1-unsafe-rust-入门)
2. [安全前置条件](#2-安全前置条件)
3. [内存生命周期与初始化](#3-内存生命周期与初始化)
4. [固定（Pinning）](#4-固定pinning)
5. [外部函数接口（FFI）](#5-外部函数接口ffi)
6. [健全性原则](#6-健全性原则)
7. [总结与练习](#7-总结与练习)

---

## 1. Unsafe Rust 入门

### 1.1 为什么需要 Unsafe？

Rust 的安全保证建立在编译器的静态分析之上。但在某些场景下，编译器无法验证代码的安全性，例如：

- **底层系统编程**：直接操作内存、硬件寄存器
- **性能优化**：绕过某些安全检查以获得更好的性能
- **与 C 代码交互**：调用 C 库函数
- **实现高级抽象**：如智能指针、容器等

`unsafe` 关键字允许你告诉编译器："我知道我在做什么，让我来负责安全性。"

### 1.2 Unsafe 解锁的五个能力

```rust
unsafe {
    // 1. 解引用裸指针
    let ptr: *const i32 = &42;
    let value = *ptr;

    // 2. 调用 unsafe 函数
    dangerous_function();

    // 3. 访问/修改可变静态变量
    GLOBAL_COUNTER += 1;

    // 4. 实现 unsafe trait（在 unsafe impl 块中）
    // unsafe impl MyTrait for MyType {}

    // 5. 访问 union 的字段
    // let value = my_union.field;
}
```

### 1.3 裸指针（Raw Pointer）

裸指针是不受借用检查器约束的指针：

```rust
// 创建裸指针（安全操作）
let mut x = 42;
let r1 = &x as *const i32;     // *const i32：不可变裸指针
let r2 = &mut x as *mut i32;   // *mut i32：可变裸指针

// 解引用裸指针（unsafe 操作）
unsafe {
    println!("{}", *r1);  // 读取
    *r2 = 100;            // 写入
}
```

裸指针的特点：
- 可以为 null
- 不保证指向有效内存
- 允许别名（多个指针指向同一内存）
- 不自动清理

### 1.4 Unsafe 函数

```rust
// 声明 unsafe 函数
unsafe fn dangerous_add(a: i32, b: i32) -> i32 {
    a + b
}

// 调用 unsafe 函数
let result = unsafe { dangerous_add(10, 20) };
```

### 1.5 可变静态变量

```rust
static mut COUNTER: u32 = 0;

unsafe {
    COUNTER += 1;
    println!("Counter: {}", COUNTER);
}

// 推荐：使用原子类型替代 static mut
use std::sync::atomic::{AtomicU32, Ordering};
static ATOMIC_COUNTER: AtomicU32 = AtomicU32::new(0);
ATOMIC_COUNTER.fetch_add(1, Ordering::SeqCst);
```

### 1.6 Union

```rust
#[repr(C)]
union IntOrFloat {
    i: i32,
    f: f32,
}

let u = IntOrFloat { i: 42 };
unsafe { println!("{}", u.i); }  // 读取 i 字段
```

---

## 2. 安全前置条件

### 2.1 什么是前置条件？

调用 unsafe 函数时，调用者必须保证某些条件成立。这些条件称为**前置条件（preconditions）**。

### 2.2 语言级前置条件

- **非 null 指针**：大多数接受指针的函数要求指针非 null
- **正确的对齐**：指针必须满足类型的对齐要求
- **有效的内存**：指针必须指向已分配的、有效的内存

```rust
let valid_ptr = &42i32 as *const i32;
let null_ptr: *const i32 = std::ptr::null();

unsafe {
    // ✅ 正确：valid_ptr 非 null 且有效
    println!("{}", std::ptr::read(valid_ptr));

    // ❌ 错误：null_ptr 为 null
    // println!("{}", std::ptr::read(null_ptr)); // 未定义行为！
}
```

### 2.3 语义级前置条件

- **有效的 bool 值**：bool 只能是 0 或 1
- **有效的枚举值**：枚举值必须在有效范围内
- **有效的 UTF-8**：字符串必须是有效的 UTF-8

### 2.4 文档化前置条件

每个 unsafe 函数都应该有 `# Safety` 文档：

```rust
/// # Safety
///
/// 调用者必须保证：
/// - `ptr` 指向有效的、已初始化的 `i32`
/// - `ptr` 满足 `i32` 的对齐要求
/// - 在调用期间 `ptr` 保持有效
unsafe fn read_value(ptr: *const i32) -> i32 {
    *ptr
}
```

---

## 3. 内存生命周期与初始化

### 3.1 为什么需要 MaybeUninit？

Rust 要求所有变量在使用前初始化。但有些场景需要延迟初始化：

- 固定大小的数组
- 容器（Vec、HashMap 等）
- FFI 交互

`MaybeUninit<T>` 允许你安全地操作未初始化的内存。

### 3.2 MaybeUninit 基础

```rust
use std::mem::MaybeUninit;

// 创建未初始化的 MaybeUninit
let mut x: MaybeUninit<i32> = MaybeUninit::uninit();

// 写入值（安全操作）
unsafe {
    x.as_mut_ptr().write(42);
}

// 读取值（unsafe，必须确保已初始化）
let value = unsafe { x.assume_init() };
assert_eq!(value, 42);
```

### 3.3 MaybeUninit 数组

```rust
let mut arr: [MaybeUninit<i32>; 5] = unsafe {
    MaybeUninit::uninit().assume_init()
};

// 逐个初始化
for (i, elem) in arr.iter_mut().enumerate() {
    unsafe { elem.as_mut_ptr().write(i as i32 * 10); }
}

// 读取数组
let initialized: Vec<i32> = unsafe {
    arr.iter().map(|x| x.assume_init_read()).collect()
};
```

### 3.4 部分初始化陷阱

```rust
// 使用 Option 更安全地处理部分初始化
struct SafeConfig {
    width: Option<u32>,
    height: Option<u32>,
}

impl SafeConfig {
    fn new() -> Self {
        SafeConfig { width: None, height: None }
    }

    fn is_complete(&self) -> bool {
        self.width.is_some() && self.height.is_some()
    }
}
```

---

## 4. 固定（Pinning）

### 4.1 Pin 的概念

`Pin<P>` 保证被包装的值不会在内存中移动。这对于自引用结构至关重要。

### 4.2 Unpin Trait

大多数类型自动实现了 `Unpin`，意味着 `Pin` 对它们没有实际约束。只有 `!Unpin` 类型才会被真正固定。

```rust
// i32, String, Vec 等都实现了 Unpin
// Pin<&mut i32> 实际上就是普通的 &mut i32
```

### 4.3 PhantomPinned

`PhantomPinned` 是一个标记类型，使包含它的类型变为 `!Unpin`：

```rust
use std::marker::PhantomPinned;

struct PinnedData {
    value: i32,
    _pin: PhantomPinned,
}

impl PinnedData {
    fn new(value: i32) -> Pin<Box<Self>> {
        Box::pin(PinnedData {
            value,
            _pin: PhantomPinned,
        })
    }
}
```

### 4.4 在 async/await 中的应用

```rust
// async fn 返回的 Future 可能包含自引用
async fn example() -> i32 {
    let data = String::from("hello");
    // data 在 await 点之间保持有效
    some_async_operation().await;
    data.len() as i32
}

// 编译器会生成类似这样的结构：
// struct ExampleFuture {
//     data: String,
//     // 可能包含指向 data 的指针
//     _pin: PhantomPinned,
// }
```

---

## 5. 外部函数接口（FFI）

### 5.1 extern "C" 声明

```rust
extern "C" {
    fn strlen(s: *const c_char) -> usize;
    fn abs(input: c_int) -> c_int;
}

// 调用
unsafe {
    let len = strlen(c_string.as_ptr());
}
```

### 5.2 #[repr(C)]

```rust
#[repr(C)]
struct CCompatible {
    x: i32,
    y: f64,
    z: u8,
}

// 内存布局与 C 相同：
// - 字段按声明顺序排列
// - 使用 C 风格的对齐和填充
```

### 5.3 安全包装器

```rust
// 不安全的 FFI 调用
extern "C" {
    fn strlen(s: *const c_char) -> usize;
}

// 安全的包装器
fn safe_strlen(s: &str) -> usize {
    match std::ffi::CString::new(s) {
        Ok(c_str) => unsafe { strlen(c_str.as_ptr()) },
        Err(_) => 0,
    }
}
```

---

## 6. 健全性原则

### 6.1 什么是健全性（Soundness）？

一个函数是**健全的**，如果它对于所有可能的输入都满足其类型签名的保证。

```rust
// 健全的函数
fn first_element<T>(slice: &[T]) -> Option<&T> {
    slice.first()  // 总是安全的
}

// 不健全的函数（危险！）
unsafe fn unsound_deref<T>(ptr: *const T) -> &T {
    &*ptr  // 可能导致未定义行为
}
```

### 6.2 安全抽象

使用 unsafe 实现安全的 API：

```rust
struct MyVec<T> {
    ptr: *mut T,
    len: usize,
    cap: usize,
}

impl<T> MyVec<T> {
    // 安全的公共 API
    fn push(&mut self, value: T) {
        // 内部使用 unsafe，但对外是安全的
        unsafe {
            self.grow_if_needed();
            self.ptr.add(self.len).write(value);
            self.len += 1;
        }
    }
}
```

### 6.3 审计 Unsafe 代码

每个 unsafe 块都应该有注释说明为什么它是安全的：

```rust
unsafe {
    // SAFETY: ptr 指向已分配的内存，且我们有独占访问权
    ptr.write(value);
}
```

---

## 7. 总结与练习

### 7.1 核心要点

| 概念 | 说明 |
|------|------|
| `unsafe` | 解锁五个额外能力，不关闭借用检查器 |
| 裸指针 | 不受约束的指针，解引用是 unsafe 的 |
| 前置条件 | 调用者必须保证的条件 |
| `MaybeUninit` | 安全地操作未初始化内存 |
| `Pin<P>` | 防止值在内存中移动 |
| `Unpin` | 大多数类型自动实现，Pin 对它们无约束 |
| `PhantomPinned` | 使类型变为 `!Unpin` |
| `extern "C"` | 声明 C 调用约定的外部函数 |
| `#[repr(C)]` | 确保与 C 兼容的内存布局 |

### 7.2 最佳实践

1. **最小化 unsafe 范围**：只在必要的地方使用 unsafe
2. **文档化前置条件**：每个 unsafe 函数都应有 `# Safety` 文档
3. **注释 unsafe 块**：说明为什么代码是安全的
4. **优先使用安全替代**：如用原子类型替代 `static mut`
5. **封装 unsafe**：将 unsafe 代码包装在安全的 API 中

### 7.3 练习

完成 `src/unsafe_deep/` 目录下的所有练习：

- `intro.rs` - Unsafe Rust 入门
- `preconditions.rs` - 安全前置条件
- `memory.rs` - 内存生命周期与初始化
- `pinning.rs` - Pin 与 Unpin
- `ffi.rs` - 外部函数接口

运行命令：
```bash
cargo run --bin unsafe-deep
cargo test --bin unsafe-deep
```

---

## 参考资源

- [Comprehensive Rust - Unsafe Rust](https://google.github.io/comprehensive-rust/zh-CN/)
- [Rust 官方文档 - Unsafe](https://doc.rust-lang.org/book/ch19-01-unsafe-rust.html)
- [The Rustonomicon](https://doc.rust-lang.org/nomicon/)
- [Rust Reference - Unsafe](https://doc.rust-lang.org/reference/unsafe-keyword.html)
