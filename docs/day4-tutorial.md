# Day 4 教程：Rust 高级主题

欢迎来到 Rust 学习的第四天！今天我们将学习 Rust 的高级主题，包括迭代器、模块、测试、错误处理和不安全 Rust。

---

## 上午课程

### 1. 迭代器

迭代器是 Rust 中处理集合的强大工具。查看 [iterators.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/day4/morning/iterators.rs)：

**基本迭代：**

```rust
let v1 = vec![1, 2, 3];
let v1_iter = v1.iter();

for val in v1_iter {
    println!("Got: {}", val);
}
```

**适配器方法：**

迭代器提供了许多适配器方法，可以链式调用：

```rust
let v2 = vec![1, 2, 3];
let total: i32 = v2.iter().sum();  // 求和

let v3 = vec![1, 2, 3];
let doubled: Vec<i32> = v3.iter().map(|x| x * 2).collect();  // 映射

let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
let evens: Vec<i32> = numbers.iter().filter(|&&x| x % 2 == 0).cloned().collect();  // 过滤
```

**自定义迭代器：**

实现 `Iterator` 特征创建自定义迭代器：

```rust
struct Counter {
    count: u32,
}

impl Counter {
    fn new() -> Counter {
        Counter { count: 0 }
    }
}

impl Iterator for Counter {
    type Item = u32;
    
    fn next(&mut self) -> Option<Self::Item> {
        self.count += 1;
        if self.count < 6 {
            Some(self.count)
        } else {
            None
        }
    }
}

let counter = Counter::new();
for num in counter {
    println!("Counter: {}", num);  // 1, 2, 3, 4, 5
}
```

**组合迭代器：**

```rust
let sum: u32 = Counter::new().zip(Counter::new().skip(1))
    .map(|(a, b)| a * b)
    .filter(|x| x % 3 == 0)
    .sum();
```

**练习要点：**

使用迭代器处理各种集合操作，实现自定义迭代器。

---

### 2. 模块

模块是组织 Rust 代码的方式。查看 [modules.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/day4/morning/modules.rs)：

**定义模块：**

```rust
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {
            println!("Adding to waitlist");
        }
    }
}

front_of_house::hosting::add_to_waitlist();
```

**使用 use 语句：**

```rust
use front_of_house::hosting;
hosting::add_to_waitlist();
```

**私有和公共：**

默认情况下，模块中的项是私有的。使用 `pub` 关键字使其变为公共：

```rust
mod restaurant {
    pub mod kitchen {
        fn cook_order() {
            println!("Cooking order");
        }
        
        pub fn serve_order() {
            cook_order();
            println!("Serving order");
        }
    }
}

restaurant::kitchen::serve_order();
// restaurant::kitchen::cook_order();  // 错误！私有方法
```

**嵌套模块：**

```rust
mod math {
    pub fn add(a: i32, b: i32) -> i32 {
        a + b
    }
    
    pub mod advanced {
        pub fn multiply(a: i32, b: i32) -> i32 {
            a * b
        }
    }
}

use math::advanced::multiply;
println!("3 * 4 = {}", multiply(3, 4));
```

**练习要点：**

组织代码到模块中，理解模块的可见性规则。

---

### 3. 测试

测试是 Rust 开发的重要部分。查看 [testing.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/day4/morning/testing.rs)：

**编写测试：**

```rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
        assert_eq!(add(-1, 1), 0);
    }
}
```

**断言宏：**

- `assert!(condition)` - 断言条件为真
- `assert_eq!(a, b)` - 断言两个值相等
- `assert_ne!(a, b)` - 断言两个值不相等

```rust
#[test]
fn test_is_even() {
    assert!(is_even(4));
    assert!(!is_even(5));
}
```

**测试 panic：**

使用 `#[should_panic]` 测试代码是否会 panic：

```rust
#[test]
#[should_panic]
fn test_division_by_zero() {
    let zero = 0;
    let _ = 1 / zero;
}
```

**运行测试：**

```bash
cargo test
```

**练习要点：**

为自己的函数编写测试，理解测试的结构和运行方式。

---

## 下午课程

### 4. 错误处理

错误处理是编写健壮程序的关键。查看 [error_handling.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/day4/afternoon/error_handling.rs)：

**Result 类型：**

`Result<T, E>` 表示可能失败的操作：

```rust
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("Cannot divide by zero"))
    } else {
        Ok(a / b)
    }
}
```

**匹配 Result：**

```rust
let result = divide(10.0, 2.0);
match result {
    Ok(v) => println!("10 / 2 = {}", v),
    Err(e) => println!("Error: {}", e),
}
```

**传播错误：**

使用 `?` 运算符传播错误：

```rust
fn read_file() -> Result<String, std::io::Error> {
    let content = std::fs::read_to_string("data.txt")?;
    Ok(content)
}
```

**Option 和 Result：**

- `Option<T>` 表示可能存在的值
- `Result<T, E>` 表示可能失败的操作

```rust
let v = vec![1, 2, 3];
let element = v.get(0);  // Option<&i32>

match element {
    Some(value) => println!("Element: {}", value),
    None => println!("Element not found"),
}
```

**练习要点：**

使用 `Result` 处理可能失败的操作，理解 `?` 运算符的使用。

---

### 5. 不安全 Rust

虽然 Rust 强调安全，但有时需要突破安全边界。查看 [unsafe_rust.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/day4/afternoon/unsafe_rust.rs)：

**unsafe 块：**

```rust
let mut x = 5;
let raw_ptr = &mut x as *mut i32;

unsafe {
    println!("Raw pointer value: {}", *raw_ptr);
    *raw_ptr = 10;
}
```

**原始指针：**

Rust 有两种原始指针：
- `*const T` - 不可变原始指针
- `*mut T` - 可变原始指针

```rust
let slice = [1, 2, 3, 4, 5];
let ptr = slice.as_ptr();

unsafe {
    println!("First element: {}", *ptr);
    println!("Second element: {}", *ptr.add(1));
}
```

**unsafe 函数：**

```rust
unsafe fn dangerous_add(a: i32, b: i32) -> i32 {
    a + b
}

let result = unsafe { dangerous_add(10, 20) };
```

**使用场景：**

unsafe Rust 主要用于：
- 与 C 代码交互
- 性能优化（绕过安全检查）
- 实现某些底层数据结构

**练习要点：**

理解 unsafe Rust 的用途和风险，谨慎使用。

---

## 今日总结

今天我们学习了：

1. **迭代器** - 基本迭代、适配器方法、自定义迭代器
2. **模块** - 组织代码、可见性、use 语句
3. **测试** - 编写测试、断言宏、运行测试
4. **错误处理** - Result 类型、匹配错误、传播错误
5. **不安全 Rust** - unsafe 块、原始指针、unsafe 函数

这些高级特性让你能够编写更复杂、更高效的 Rust 程序。

---

## 今日总总结

经过四天的学习，你已经掌握了 Rust 的核心知识：

**Day 1 - 基础语法**：Hello World、类型和值、控制流、元组和数组、引用、用户定义类型

**Day 2 - 中级特性**：模式匹配、方法和特征、泛型、标准库类型和特征

**Day 3 - 内存安全**：内存管理、智能指针、借用、生命周期

**Day 4 - 高级主题**：迭代器、模块、测试、错误处理、不安全 Rust

恭喜你完成了 Comprehensive Rust 基础课程！接下来可以继续学习并发编程、异步编程、嵌入式开发等进阶主题。

---

## 综合作业

1. 实现一个命令行计算器，支持加减乘除和错误处理
2. 创建一个链表数据结构，实现迭代器
3. 编写一个简单的测试框架
4. 使用 `Rc` 和 `RefCell` 实现一个共享的状态管理器
5. 阅读并理解 Rust 标准库中的一个模块的实现

继续练习，祝你在 Rust 学习之路上越走越远！