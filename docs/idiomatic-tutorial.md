# 地道 Rust (Idiomatic Rust) 教程

本教程对应 Comprehensive Rust 课程的"地道 Rust"轨道，涵盖 API 设计、类型系统利用和多态三大核心主题。

---

## 第一部分：API 设计基础

### 1.1 文档注释 (Doc Comments)

Rust 提供三种文档注释方式：

#### 模块级文档注释 (`//!`)

放在文件顶部，描述整个模块的用途：

```rust
//! # 我的模块
//!
//! 这个模块提供了一些有用的功能。
//! 支持 Markdown 格式。
```

#### 函数/类型级文档注释 (`///`)

放在被注释项的前面，描述具体函数或结构体：

```rust
/// 计算两个数的最大公约数。
///
/// # 参数
///
/// * `a` - 第一个正整数
/// * `b` - 第二个正整数
///
/// # 返回值
///
/// 返回 `a` 和 `b` 的最大公约数。
///
/// # 示例
///
/// ```
/// let result = gcd(12, 8);
/// assert_eq!(result, 4);
/// ```
pub fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}
```

#### 属性形式文档注释 (`#[doc]`)

适用于需要动态生成文档内容的场景：

```rust
#[doc = "这个函数执行特殊操作"]
pub fn special() {}
```

#### 文档中的代码示例

文档注释中的代码块会被 `cargo test --doc` 自动测试：

```rust
/// ```
/// let x = 2 + 2;
/// assert_eq!(x, 4);
/// ```
pub fn documented_function() {}
```

### 1.2 命名约定 (Naming Conventions)

Rust 标准库有一套统一的命名约定，遵循这些约定可以让 API 更加一致和易用：

| 方法模式 | 含义 | 示例 |
|---------|------|------|
| `new()` | 基本构造函数 | `Vec::new()`, `String::new()` |
| `with_*()` | 带参数的构造函数 | `String::with_capacity(10)` |
| `is_*()` | 返回 `bool` 的判断 | `str::is_empty()`, `Option::is_some()` |
| `_mut()` | 修改自身的可变方法 | `Vec::sort_mut()`, `String::push_str()` |
| `try_*()` | 可能失败的操作 | `str::parse()`, `fs::File::open()` |
| `to_*()` | 拥有所有权的转换 | `str::to_string()`, `i32::to_f64()` |
| `as_*()` / `ref_*()` | 借用视图 | `Vec::as_slice()`, `str::as_bytes()` |
| `from()` / `into()` | `From`/`Into` trait | `String::from("hello")` |
| `by_*()` | 按某种方式操作 | `slice::iter()` (按迭代器方式) |
| `get()` / `set()` | 获取/设置值 | `slice::get(0)` |

**关键原则：**
- `to_*()` 通常消耗 `self`（拥有所有权）
- `as_*()` 通常借用 `&self`（返回引用）
- `_mut()` 后缀表示方法会修改内部状态

### 1.3 常用 Trait 实现

为自定义类型实现常用 trait 是 Rust API 设计的核心：

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Point {
    x: i32,
    y: i32,
}

impl std::fmt::Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
```

**必须实现的 trait：**
- `Debug` - 调试输出 (`{:?}`)
- `Display` - 用户友好输出 (`{}`)
- `PartialEq` / `Eq` - 相等性比较
- `Clone` / `Copy` - 复制语义

**推荐实现的 trait：**
- `PartialOrd` / `Ord` - 排序比较
- `Hash` - 作为 HashMap 键
- `From` / `Into` - 类型转换
- `Default` - 默认值

---

## 第二部分：利用类型系统

### 2.1 新类型模式 (Newtype Pattern)

新类型模式用单字段元组结构体包装基本类型，提供编译期类型安全：

```rust
/// 类型安全的距离
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Meters(f64);

/// 类型安全的时间
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Seconds(f64);

/// 类型安全的速度
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct MetersPerSecond(f64);

impl std::ops::Div<Seconds> for Meters {
    type Output = MetersPerSecond;
    fn div(self, rhs: Seconds) -> MetersPerSecond {
        MetersPerSecond(self.0 / rhs.0)
    }
}
```

**优点：**
1. 编译期类型检查 - 防止混淆不同含义的值
2. 为外部类型实现 trait - 解决孤儿规则
3. 零性能开销 - 编译器会优化掉包装层
4. 自文档化 - 类型名本身就是文档

### 2.2 RAII 和 Drop

Rust 通过 RAII（资源获取即初始化）模式自动管理资源：

```rust
/// 计时器：开始时记录时间，Drop 时打印耗时
struct Timer {
    name: String,
    start: std::time::Instant,
}

impl Timer {
    fn new(name: &str) -> Self {
        println!("[{}] 开始计时", name);
        Timer {
            name: name.to_string(),
            start: std::time::Instant::now(),
        }
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        println!("[{}] 结束，耗时: {:?}", self.name, self.start.elapsed());
    }
}

// 使用
{
    let _t = Timer::new("操作");
    // 执行一些操作...
}  // Timer 在这里自动 drop
```

**关键点：**
- 构造时获取资源，Drop 时释放资源
- Drop 按反向构造顺序执行
- 即使发生 panic，Drop 也会执行
- `std::mem::drop()` 可以提前释放资源

### 2.3 扩展 Trait (Extension Traits)

为外部类型添加自定义方法的标准方式：

```rust
/// 为 str 类型添加扩展方法
trait StringExt {
    fn reversed(&self) -> String;
    fn truncate_with_ellipsis(&self, max_len: usize) -> String;
}

impl StringExt for str {
    fn reversed(&self) -> String {
        self.chars().rev().collect()
    }

    fn truncate_with_ellipsis(&self, max_len: usize) -> String {
        if self.len() <= max_len {
            self.to_string()
        } else {
            format!("{}...", &self[..max_len])
        }
    }
}

// 使用
let text = "Hello, World!";
println!("{}", text.reversed());           // "!dlroW ,olleH"
println!("{}", text.truncate_with_ellipsis(5)); // "Hello..."
```

**要点：**
- 扩展 trait 与类型在同一 crate 中（避免孤儿规则）
- 零开销抽象 - 编译器会内联这些方法
- 常见例子：`itertools` crate

### 2.4 类型状态模式 (Typestate Pattern)

在编译期通过类型系统追踪对象状态：

```rust
// 状态类型（零大小类型）
struct Disconnected;
struct Connected;

// 带状态的连接
struct Connection<S> {
    addr: String,
    _state: std::marker::PhantomData<S>,
}

impl Connection<Disconnected> {
    fn connect(addr: &str) -> Self {
        Connection {
            addr: addr.to_string(),
            _state: std::marker::PhantomData,
        }
    }

    // 状态转换：Disconnected -> Connected
    fn start(self) -> Connection<Connected> {
        println!("连接到 {}", self.addr);
        Connection {
            addr: self.addr,
            _state: std::marker::PhantomData,
        }
    }
}

impl Connection<Connected> {
    // 只有 Connected 状态才能发送数据
    fn send(&self, data: &str) {
        println!("发送: {}", data);
    }
}

// 使用
let conn = Connection::connect("localhost");
let conn = conn.start();
conn.send("hello");
// conn.connect("...");  // ❌ 编译错误！Connected 状态没有 connect 方法
```

**优点：**
- 编译期状态检查
- 零运行时开销
- 自文档化的状态机

---

## 第三部分：多态

### 3.1 Trait vs 继承

Rust 没有传统的类继承，而是通过 trait 组合实现多态：

```rust
// 传统 OOP: class Soldier extends Unit implements Movable, Attackable
// Rust: struct Soldier + impl Movable + impl Attackable

trait Movable {
    fn speed(&self) -> f64;
    fn move_forward(&mut self, distance: f64);
}

trait Attackable {
    fn attack_power(&self) -> f64;
}

struct Soldier {
    name: String,
    position: f64,
    strength: f64,
}

impl Movable for Soldier { /* ... */ }
impl Attackable for Soldier { /* ... */ }

// Engineer 只实现 Movable，不实现 Attackable
// 这在编译期就保证了工程师不能攻击！
struct Engineer { name: String, position: f64 }
impl Movable for Engineer { /* ... */ }
// Engineer 没有实现 Attackable - 编译期安全检查
```

### 3.2 dyn Trait 动态分派

使用 trait 对象在运行时确定调用哪个实现：

```rust
trait Shape {
    fn area(&self) -> f64;
    fn describe(&self) -> String;
}

struct Circle { radius: f64 }
struct Rectangle { width: f64, height: f64 }

impl Shape for Circle { /* ... */ }
impl Shape for Rectangle { /* ... */ }

// 动态分派：运行时通过 vtable 确定调用哪个实现
fn print_area(shape: &dyn Shape) {
    println!("面积: {}", shape.area());
}

// 异构集合：存储不同类型
let shapes: Vec<Box<dyn Shape>> = vec![
    Box::new(Circle { radius: 5.0 }),
    Box::new(Rectangle { width: 4.0, height: 6.0 }),
];
```

**对象安全条件：**
1. 方法的 Self 类型只出现在接收者位置
2. 没有泛型类型参数
3. 没有返回 Self 的方法（除非 `where Self: Sized`）

### 3.3 泛型 vs Trait 对象

| 特性 | 泛型（静态分派） | dyn Trait（动态分派） |
|------|----------------|---------------------|
| 语法 | `<T: Trait>` | `&dyn Trait` |
| 何时确定 | 编译时 | 运行时 |
| 性能 | 零成本抽象 | vtable 查找开销 |
| 代码膨胀 | 有（每种类型一份） | 无 |
| 异构集合 | 不支持 | 支持 |

```rust
// 泛型 - 编译时确定
fn largest<T: PartialOrd>(list: &[T]) -> &T { /* ... */ }

// 动态分派 - 运行时确定
fn print_shape(shape: &dyn Shape) { /* ... */ }
```

### 3.4 覆盖实现 (Blanket Implementations)

为所有满足条件的类型自动实现 trait：

```rust
trait Describable {
    fn describe(&self) -> String;
}

// 为所有实现了 Display + Debug 的类型自动实现 Describable
impl<T: std::fmt::Display + std::fmt::Debug> Describable for T {
    fn describe(&self) -> String {
        format!("Display: {}, Debug: {:?}", self, self)
    }
}

// 现在所有 Display + Debug 类型都有 describe() 方法
let num = 42;
println!("{}", num.describe()); // "Display: 42, Debug: 42"
```

### 3.5 密封 Trait (Sealed Traits)

允许使用 trait 但阻止外部 crate 实现：

```rust
mod private {
    pub trait Sealed {}
}

trait MyTrait: private::Sealed {
    fn method(&self);
}

// 本地类型可以实现
struct MyType;
impl private::Sealed for MyType {}
impl MyTrait for MyType {
    fn method(&self) { println!("方法调用"); }
}

// 外部 crate 可以使用 MyTrait，但不能为新类型实现它
// 因为无法访问 private::Sealed
```

---

## 练习总结

### 练习清单

1. **API 设计**
   - 为一个 `Config` 结构体编写完整的文档注释
   - 为 `BinaryTree<T>` 实现 `new()`, `is_empty()`, `len()`, `contains()`, `insert_mut()`, `try_remove()`, `to_vec()`, `as_slice()` 等方法
   - 为自定义类型实现 `Debug`, `Display`, `PartialEq`, `Ord`, `Hash`

2. **类型系统**
   - 用新类型模式为 `UserId(u64)` 和 `OrderId(u64)` 创建类型安全的 ID
   - 实现一个 `DatabaseGuard` RAII 守卫，在 Drop 时自动关闭连接
   - 为 `Vec<T>` 添加扩展方法 `mean()` 和 `median()`
   - 设计一个编译期类型状态的 HTTP 客户端（Build → Ready → Sending → Done）

3. **多态**
   - 用 trait 组合设计一个游戏单位系统（Movable, Attackable, Healable）
   - 实现 `dyn Drawable` 的异构图形集合，计算总面积
   - 用覆盖实现为 `Vec<T>` 添加 `to_json()` 方法
   - 实现一个密封 trait 保护你的库 API

### 运行方式

```bash
# 运行地道 Rust 练习
cargo run --bin idiomatic

# 生成并查看文档
cargo doc --open
```

### 推荐阅读

- [Comprehensive Rust - Idiomatic Rust](https://google.github.io/comprehensive-rust/zh-CN/)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- [Effective Rust](https://www.lurklurk.org/effective-rust/)
