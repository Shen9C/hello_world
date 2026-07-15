# Day 1 教程：Rust 基础入门

欢迎来到 Rust 学习之旅的第一天！今天我们将学习 Rust 的基础语法，包括 Hello World、类型和值、控制流、元组和数组、引用以及用户定义类型。

---

## 上午课程

### 1. Hello World

这是每个编程语言学习的起点。让我们看看 [hello_world.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/day1/morning/hello_world.rs) 中的代码：

```rust
fn main() {
    println!("Hello 🌍!");
}
```

**关键点解释：**

- `fn` 是函数定义的关键字，`main` 函数是程序的入口点
- `println!` 是一个宏（macro），用于输出文本到控制台。注意末尾的感叹号，表示这是宏调用而不是普通函数
- Rust 字符串支持 Unicode，可以包含表情符号等特殊字符

**练习要点：**

运行这个程序，你会看到 "Hello 🌍!" 输出。尝试修改字符串内容，添加自己的名字，看看输出会有什么变化。

---

### 2. 类型和值

接下来我们学习 Rust 的基本类型和值。查看 [types_and_values.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/day1/morning/types_and_values.rs)：

**基本类型：**

- **整数类型**：`i32`（32位有符号整数）、`u32`（32位无符号整数）、`i64`、`u64` 等
- **浮点类型**：`f32`（32位浮点数）、`f64`（64位浮点数）
- **布尔类型**：`bool`，值为 `true` 或 `false`
- **字符类型**：`char`，用单引号包裹，可以是任何 Unicode 字符
- **字符串类型**：`&str`（字符串切片）和 `String`（可增长的字符串）

**变量声明：**

```rust
let x: i32 = 42;      // 显式指定类型
let y = 3.14;         // 类型推导，Rust 自动推断为 f64
let z = true;         // 类型推导为 bool
```

**算术运算：**

Rust 支持常见的算术运算符：`+`、`-`、`*`、`/`、`%`

```rust
let sum = x + 10;      // 加法
let product = y * 2.0; // 乘法
let remainder = 10 % 3; // 取模
```

**练习要点：**

尝试声明不同类型的变量，进行各种算术运算，观察结果的类型和值。

---

### 3. 控制流基础

控制流是编程的核心，让我们学习条件判断和循环。查看 [control_flow_basics.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/day1/morning/control_flow_basics.rs)：

**条件判断（if-else）：**

```rust
let num = 42;

if num > 50 {
    println!("{} is greater than 50", num);
} else if num == 42 {
    println!("{} is the answer!", num);
} else {
    println!("{} is less than 50", num);
}
```

注意：Rust 的 `if` 语句不需要括号包裹条件，但必须使用花括号包裹代码块。

**if 表达式：**

Rust 的 `if` 是一个表达式，可以返回值：

```rust
let result = if num % 2 == 0 { "even" } else { "odd" };
```

**循环：**

1. **for 循环**：用于遍历范围或集合

```rust
for i in 1..=5 {
    println!("Count: {}", i);
}
```

`1..=5` 表示从 1 到 5（包含 5）的范围。

2. **while 循环**：当条件为真时执行

```rust
let mut counter = 0;
while counter < 5 {
    println!("While count: {}", counter);
    counter += 1;
}
```

3. **loop 循环**：无限循环，需要手动 break

```rust
let mut n = 3;
loop {
    println!("Loop iteration: {}", n);
    n -= 1;
    if n == 0 {
        break;
    }
}
```

**练习要点：**

尝试使用不同的循环方式实现相同的功能，理解它们之间的区别。

---

## 下午课程

### 4. 元组和数组

元组和数组是 Rust 中存储多个值的方式。查看 [tuples_and_arrays.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/day1/afternoon/tuples_and_arrays.rs)：

**元组（Tuple）：**

元组可以存储不同类型的值，长度固定：

```rust
let person = ("Alice", 30, 165.5);
println!("Name: {}", person.0);  // 使用索引访问
println!("Age: {}", person.1);
```

**解构元组：**

可以将元组的值解构为单独的变量：

```rust
let (name, age, height) = person;
println!("{} is {} years old", name, age);
```

**数组（Array）：**

数组存储相同类型的值，长度固定：

```rust
let numbers = [1, 2, 3, 4, 5];
println!("First element: {}", numbers[0]);
println!("Array length: {}", numbers.len());
```

**初始化数组：**

```rust
let mut squares = [0; 5];  // 创建包含 5 个 0 的数组
```

**练习要点：**

创建包含不同类型数据的元组，使用数组存储一系列相关的值，练习访问和修改它们。

---

### 5. 引用

引用是 Rust 的核心特性之一，用于在不转移所有权的情况下访问数据。查看 [references.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/day1/afternoon/references.rs)：

**共享引用（&）：**

共享引用允许读取数据，但不能修改。可以有多个共享引用：

```rust
let x = 42;
let r = &x;
println!("x = {}, r = {}", x, *r);
```

`*r` 是解引用操作，获取引用指向的值。

**独占引用（&mut）：**

独占引用允许修改数据，但同一时间只能有一个独占引用：

```rust
let mut y = 100;
let r_mut = &mut y;
*r_mut = 200;
```

**引用作为函数参数：**

```rust
fn calculate_length(s: &String) -> usize {
    s.len()
}

let s = String::from("hello");
let len = calculate_length(&s);
```

**练习要点：**

创建函数，使用引用作为参数，理解共享引用和独占引用的区别。

---

### 6. 用户定义类型

Rust 允许你定义自己的数据类型，包括结构体（struct）和枚举（enum）。查看 [user_defined_types.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/day1/afternoon/user_defined_types.rs)：

**结构体（struct）：**

```rust
struct Point {
    x: i32,
    y: i32,
}

let p = Point { x: 10, y: 20 };
```

**为结构体添加方法：**

```rust
impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
    
    fn grow(&mut self, factor: f64) {
        self.width = (self.width as f64 * factor) as u32;
    }
}
```

`self` 是结构体的实例，`&self` 表示借用，`&mut self` 表示可变借用。

**枚举（enum）：**

枚举用于表示一组相关的值：

```rust
enum Color {
    Red,
    Green,
    Blue,
    Custom(u8, u8, u8),  // 带数据的变体
}
```

**模式匹配枚举：**

```rust
let c = Color::Custom(128, 0, 128);
match c {
    Color::Red => println!("Red"),
    Color::Custom(r, g, b) => println!("RGB({}, {}, {})", r, g, b),
    // ... 其他分支
}
```

**练习要点：**

定义自己的结构体和枚举，为它们添加方法，使用模式匹配处理不同的情况。

---

## 今日总结

今天我们学习了：

1. **Hello World**：Rust 程序的基本结构，宏的使用
2. **类型和值**：Rust 的基本数据类型，变量声明，类型推导
3. **控制流基础**：if-else 条件判断，for/while/loop 循环
4. **元组和数组**：存储多个值的方式，解构操作
5. **引用**：共享引用和独占引用，借用的概念
6. **用户定义类型**：结构体和枚举的定义和使用

这些是 Rust 编程的基础，理解这些概念对于后续学习至关重要。建议多运行代码，修改参数，观察结果，加深理解。

---

## 作业

1. 修改 Hello World 程序，让它输出你的名字和一句欢迎语
2. 编写一个程序，计算两个数的和、差、积、商
3. 使用循环打印乘法表
4. 定义一个 `Person` 结构体，包含姓名、年龄、职业，并添加一个 `greet` 方法
5. 定义一个 `Shape` 枚举，包含圆形、矩形、正方形，实现计算面积的方法

完成后运行 `cargo test` 检查是否通过测试！