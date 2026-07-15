# Day 3 教程：Rust 内存安全

欢迎来到 Rust 学习的第三天！今天我们将深入学习 Rust 的核心特性——内存安全，包括内存管理、智能指针、借用和生命周期。

---

## 上午课程

### 1. 内存管理

Rust 的内存管理是其最独特的特性之一，通过所有权系统实现零成本的内存安全。查看 [memory_management.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/day3/morning/memory_management.rs)：

**所有权规则：**

Rust 的所有权系统有三条规则：

1. 每个值都有一个所有者（owner）
2. 值在任意时刻只能有一个所有者
3. 当所有者离开作用域，值将被丢弃

**移动语义：**

当你将一个值赋给另一个变量时，所有权会转移（移动）：

```rust
let s1 = String::from("hello");
let s2 = s1;  // s1 的所有权移动到 s2
// println!("{}", s1);  // 错误！s1 不再有效
println!("{}", s2);  // 正确
```

**克隆（clone）：**

如果你需要深拷贝数据，可以使用 `clone`：

```rust
let s1 = String::from("hello");
let s2 = s1.clone();  // 创建独立副本
println!("s1: {}, s2: {}", s1, s2);  // 两个都有效
```

**复制语义：**

对于简单类型（如整数、浮点数、布尔值等），Rust 使用复制语义：

```rust
let x = 5;
let y = x;  // 复制值，x 和 y 都有效
println!("x: {}, y: {}", x, y);
```

**函数中的所有权：**

```rust
fn takes_ownership(s: String) {
    println!("Took ownership of: {}", s);
}  // s 在这里被丢弃

fn makes_copy(x: i32) {
    println!("Copied value: {}", x);
}  // x 是复制的，原变量不受影响

let s = String::from("hello");
takes_ownership(s);  // s 的所有权被转移
// println!("{}", s);  // 错误！

let x = 5;
makes_copy(x);
println!("x is still valid: {}", x);  // 正确
```

**返回所有权：**

```rust
fn gives_ownership() -> String {
    String::from("returned")
}

fn takes_and_gives_back(s: String) -> String {
    s
}
```

**练习要点：**

理解所有权的移动和复制语义，编写函数传递和返回所有权。

---

### 2. 智能指针

智能指针是 Rust 中管理内存的重要工具，它们实现了 `Deref` 和 `Drop` 特征。查看 [smart_pointers.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/day3/morning/smart_pointers.rs)：

**Box<T>：**

`Box` 是最简单的智能指针，用于在堆上分配数据：

```rust
let b = Box::new(5);
println!("b contains: {}", b);
println!("*b = {}", *b);  // 解引用
```

`Box` 常用于：
- 在编译时不确定大小的类型
- 递归类型定义

```rust
enum List {
    Cons(i32, Box<List>),
    Nil,
}

use List::{Cons, Nil};
let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
```

**Rc<T>：**

`Rc`（引用计数）允许多个所有者共享数据：

```rust
use std::rc::Rc;

let x = Rc::new(5);
let y = Rc::clone(&x);  // 增加引用计数
let z = Rc::clone(&x);

println!("Reference count: {}", Rc::strong_count(&x));  // 3
```

`Rc` 仅适用于单线程场景。

**RefCell<T>：**

`RefCell` 允许在不可变引用的情况下修改数据（内部可变性）：

```rust
use std::cell::RefCell;

let data = RefCell::new(5);
{
    let mut mutable = data.borrow_mut();
    *mutable = 10;
}
println!("Data: {}", data.borrow());  // 10
```

**练习要点：**

理解不同智能指针的用途，选择合适的指针类型解决问题。

---

## 下午课程

### 3. 借用

借用是在不转移所有权的情况下访问数据的方式。查看 [borrowing.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/day3/afternoon/borrowing.rs)：

**借用规则：**

1. 同一时刻可以有任意数量的共享引用（`&T`）
2. 同一时刻只能有一个独占引用（`&mut T`）
3. 不能同时有共享引用和独占引用

**共享引用：**

```rust
let s1 = String::from("hello");
let s2 = String::from("world");

let r1 = &s1;
let r2 = &s1;  // 多个共享引用没问题
println!("r1: {}, r2: {}", r1, r2);
```

**独占引用：**

```rust
let mut s = String::from("hello");
let r1 = &mut s;
*r1 = String::from("world");
// let r2 = &mut s;  // 错误！同一时刻只能有一个独占引用
```

**借用作用域：**

```rust
let mut s = String::from("hello");
{
    let r1 = &mut s;
    *r1 = String::from("world");
}  // r1 离开作用域
let r2 = &s;  // 现在可以创建共享引用
println!("r2: {}", r2);
```

**切片引用：**

```rust
let v = vec![1, 2, 3, 4, 5];
let slice = &v[1..4];  // 切片引用
println!("Slice: {:?}", slice);
```

**练习要点：**

理解借用规则，避免借用冲突。

---

### 4. 生命周期

生命周期确保引用在使用期间始终有效。查看 [lifetimes.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/day3/afternoon/lifetimes.rs)：

**生命周期标注：**

生命周期标注使用 `'a` 表示：

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

这个函数表示返回的引用的生命周期与参数中较短的生命周期相同。

**结构体中的生命周期：**

```rust
struct ImportantExcerpt<'a> {
    part: &'a str,
}

let novel = String::from("Call me Ishmael. Some years ago...");
let first_sentence = novel.split('.').next().expect("Could not find a '.'");
let i = ImportantExcerpt { part: first_sentence };
```

**方法中的生命周期：**

```rust
impl<'a> ImportantExcerpt<'a> {
    fn level(&self) -> i32 {
        3
    }
    
    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("Attention please: {}", announcement);
        self.part
    }
}
```

**生命周期省略规则：**

Rust 编译器有一套规则，可以自动推断某些情况下的生命周期，无需显式标注。主要规则：

1. 每个引用参数都有自己的生命周期参数
2. 如果只有一个输入生命周期参数，它被赋予所有输出生命周期参数
3. 如果有多个输入生命周期参数，但其中一个是 `&self` 或 `&mut self`，则 `self` 的生命周期被赋予所有输出生命周期参数

**练习要点：**

理解生命周期的作用，为函数和结构体添加正确的生命周期标注。

---

## 今日总结

今天我们学习了：

1. **内存管理** - 所有权规则、移动语义、克隆、函数中的所有权传递
2. **智能指针** - Box、Rc、RefCell 的用途和区别
3. **借用** - 共享引用、独占引用、借用规则
4. **生命周期** - 生命周期标注、结构体中的生命周期、省略规则

这些特性共同构成了 Rust 的内存安全体系，理解它们是掌握 Rust 的关键。

---

## 作业

1. 编写一个函数，接收两个字符串，返回较长的那个（使用生命周期）
2. 使用 `Rc` 和 `RefCell` 实现一个共享的配置对象
3. 定义一个包含引用字段的结构体，实现方法
4. 使用 `Box` 创建一个链表数据结构
5. 编写程序验证借用规则（尝试创建冲突的借用）

完成后运行 `cargo test` 检查是否通过测试！