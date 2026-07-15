# Day 2 教程：Rust 中级特性

欢迎来到 Rust 学习的第二天！今天我们将深入学习 Rust 的中级特性，包括模式匹配、方法和特征、泛型以及标准库。

---

## 上午课程

### 1. 模式匹配

模式匹配是 Rust 最强大的特性之一，让你可以优雅地处理复杂的数据结构。查看 [pattern_matching.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/day2/morning/pattern_matching.rs)：

**match 表达式：**

`match` 表达式用于匹配不同的模式，类似于其他语言的 switch-case，但功能更强大：

```rust
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}
```

**匹配 Option：**

模式匹配特别适合处理 `Option` 类型：

```rust
fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

let five = Some(5);
let six = plus_one(five);  // Some(6)
let none = plus_one(None); // None
```

**匹配范围和多个模式：**

```rust
let dice_roll = 3;
match dice_roll {
    1 => println!("You rolled a 1!"),
    2 => println!("You rolled a 2!"),
    3 => println!("You rolled a 3!"),
    4 | 5 => println!("You rolled a 4 or 5!"),  // 多个模式
    6 => println!("You rolled a 6!"),
    _ => println!("Invalid roll"),  // 默认模式
}
```

**解构元组：**

```rust
let numbers = (1, 2, 3);
match numbers {
    (1, x, 3) => println!("Middle number: {}", x),  // 解构特定位置
    _ => println!("Not matching pattern"),
}
```

**练习要点：**

尝试使用模式匹配处理不同的数据结构，理解 `match` 的穷尽性要求。

---

### 2. 方法和特征

方法和特征是 Rust 实现面向对象特性的方式。查看 [methods_and_traits.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/day2/morning/methods_and_traits.rs)：

**为结构体添加方法：**

使用 `impl` 块为结构体添加方法：

```rust
struct Circle {
    radius: f64,
}

impl Circle {
    fn new(radius: f64) -> Self {
        Circle { radius }
    }
    
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
    
    fn grow(&mut self, factor: f64) {
        self.radius *= factor;
    }
}
```

**特征（Trait）：**

特征定义了一组方法的接口，类似于其他语言的接口：

```rust
trait Shape {
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;
    
    fn describe(&self) {
        println!("This shape has area {} and perimeter {}", 
                 self.area(), self.perimeter());
    }
}
```

**为类型实现特征：**

```rust
struct Rectangle {
    width: f64,
    height: f64,
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
    
    fn perimeter(&self) -> f64 {
        2.0 * (self.width + self.height)
    }
}
```

**特征作为参数：**

```rust
fn print_shape_info(s: &impl Shape) {
    println!("Area: {}, Perimeter: {}", s.area(), s.perimeter());
}

let rect = Rectangle { width: 3.0, height: 4.0 };
print_shape_info(&rect);
```

**练习要点：**

定义自己的特征，为不同类型实现特征，理解特征的多态性。

---

### 3. 泛型

泛型允许你编写可重用的代码，处理多种类型。查看 [generics.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/day2/morning/generics.rs)：

**泛型函数：**

```rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

let number_list = vec![34, 50, 25, 100, 65];
let char_list = vec!['y', 'm', 'a', 'q'];

println!("Largest number: {}", largest(&number_list));
println!("Largest char: {}", largest(&char_list));
```

`<T: PartialOrd>` 表示类型参数 `T` 必须实现 `PartialOrd` 特征（用于比较）。

**泛型结构体：**

```rust
struct Point<T> {
    x: T,
    y: T,
}

let integer_point = Point { x: 5, y: 10 };
let float_point = Point { x: 1.0, y: 4.5 };
```

**多个泛型参数：**

```rust
struct MultiPoint<T, U> {
    x: T,
    y: U,
}

let mp = MultiPoint { x: 5, y: 3.14 };  // x 是 i32，y 是 f64
```

**泛型枚举：**

```rust
enum Option<T> {
    Some(T),
    None,
}
```

这正是标准库中 `Option` 类型的定义！

**练习要点：**

编写泛型函数和泛型结构体，理解类型约束的作用。

---

## 下午课程

### 4. 标准库类型

Rust 的标准库提供了许多有用的数据类型。查看 [std_types.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/day2/afternoon/std_types.rs)：

**String：**

`String` 是可增长的字符串类型：

```rust
let s1 = String::from("hello");
let mut s2 = String::from("world");
s2.push_str("!");

let s3 = s1 + &s2;  // 字符串拼接
```

**Vec：**

`Vec<T>` 是动态数组：

```rust
let mut v = Vec::new();
v.push(1);
v.push(2);
v.push(3);

let numbers = vec![1, 2, 3, 4, 5];  // 快捷初始化
```

**HashMap：**

`HashMap<K, V>` 是键值对集合：

```rust
use std::collections::HashMap;

let mut scores = HashMap::new();
scores.insert(String::from("Blue"), 10);
scores.insert(String::from("Yellow"), 50);

let result = scores.get("Blue");  // Option<&i32>
```

**切片（Slice）：**

切片是对数组或字符串的引用，不拥有所有权：

```rust
let a = [1, 2, 3, 4, 5];
let b = &a[1..];  // 从索引 1 到末尾

let text = "hello world";
let word = &text[0..5];  // "hello"
```

**练习要点：**

使用标准库类型实现常见的数据结构操作，理解它们的特点和用途。

---

### 5. 标准库特征

标准库定义了许多常用的特征。查看 [std_traits.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/day2/afternoon/std_traits.rs)：

**Display 和 Debug：**

用于格式化输出：

```rust
struct Point {
    x: i32,
    y: i32,
}

impl std::fmt::Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl std::fmt::Debug for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Point")
            .field("x", &self.x)
            .field("y", &self.y)
            .finish()
    }
}

let p = Point { x: 3, y: 4 };
println!("Point: {}", p);      // 使用 Display
println!("Point debug: {:?}", p);  // 使用 Debug
```

**运算符重载：**

通过实现 `std::ops` 模块中的特征来重载运算符：

```rust
impl std::ops::Add for Point {
    type Output = Point;
    
    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

let p1 = Point { x: 1, y: 2 };
let p2 = Point { x: 3, y: 4 };
let p3 = p1 + p2;  // Point { x: 4, y: 6 }
```

**Iterator 特征：**

用于创建迭代器：

```rust
let numbers = vec![1, 2, 3, 4, 5];
let doubled: Vec<i32> = numbers.iter().map(|x| x * 2).collect();
let evens: Vec<i32> = numbers.into_iter().filter(|x| x % 2 == 0).collect();
```

**练习要点：**

为自定义类型实现标准库特征，理解特征的用途和实现方式。

---

## 今日总结

今天我们学习了：

1. **模式匹配** - match 表达式、匹配 Option、解构数据结构
2. **方法和特征** - 为结构体添加方法、定义和实现特征
3. **泛型** - 泛型函数、泛型结构体、类型约束
4. **标准库类型** - String、Vec、HashMap、切片
5. **标准库特征** - Display、Debug、运算符重载、Iterator

这些中级特性让 Rust 代码更加灵活和可复用。理解特征和泛型是掌握 Rust 的关键。

---

## 作业

1. 使用模式匹配实现一个计算器，支持加减乘除
2. 定义一个 `Animal` 枚举，包含多种动物，实现 `make_sound` 方法
3. 编写一个泛型函数，计算两个值的最大值
4. 使用 HashMap 实现一个简单的电话簿
5. 为自定义结构体实现 `Add` 和 `Display` 特征

完成后运行 `cargo test` 检查是否通过测试！