# Comprehensive Rust Practice

基于 Google Comprehensive Rust 课程的学习项目，包含每天课程的练习代码。

## 项目结构

```
src/
├── day1/
│   ├── morning/
│   │   ├── main.rs
│   │   ├── hello_world.rs
│   │   ├── types_and_values.rs
│   │   └── control_flow_basics.rs
│   └── afternoon/
│       ├── main.rs
│       ├── tuples_and_arrays.rs
│       ├── references.rs
│       └── user_defined_types.rs
├── day2/
│   ├── morning/
│   │   ├── main.rs
│   │   ├── pattern_matching.rs
│   │   ├── methods_and_traits.rs
│   │   └── generics.rs
│   └── afternoon/
│       ├── main.rs
│       ├── std_types.rs
│       └── std_traits.rs
├── day3/
│   ├── morning/
│   │   ├── main.rs
│   │   ├── memory_management.rs
│   │   └── smart_pointers.rs
│   └── afternoon/
│       ├── main.rs
│       ├── borrowing.rs
│       └── lifetimes.rs
└── day4/
    ├── morning/
    │   ├── main.rs
    │   ├── iterators.rs
    │   ├── modules.rs
    │   └── testing.rs
    └── afternoon/
        ├── main.rs
        ├── error_handling.rs
        └── unsafe_rust.rs
```

## 课程大纲

### Day 1 - 基础语法
- **上午**: Hello World、类型和值、控制流基础
- **下午**: 元组和数组、引用、用户定义类型

### Day 2 - 中级特性
- **上午**: 模式匹配、方法和特征、泛型
- **下午**: 标准库类型、标准库特征

### Day 3 - 内存安全
- **上午**: 内存管理、智能指针
- **下午**: 借用、生命周期

### Day 4 - 高级主题
- **上午**: 迭代器、模块、测试
- **下午**: 错误处理、不安全 Rust

## 运行方式

```bash
# 运行第一天上午的练习
cargo run --bin day1-morning

# 运行第一天下午的练习
cargo run --bin day1-afternoon

# 运行第二天上午的练习
cargo run --bin day2-morning

# 运行第二天下午的练习
cargo run --bin day2-afternoon

# 运行第三上午的练习
cargo run --bin day3-morning

# 运行第三下午的练习
cargo run --bin day3-afternoon

# 运行第四上午的练习
cargo run --bin day4-morning

# 运行第四下午的练习
cargo run --bin day4-afternoon

# 运行所有测试
cargo test
```

## 代码检查

```bash
cargo clippy
```

## 参考资料

- [Comprehensive Rust 课程](https://google.github.io/comprehensive-rust/zh-CN/)
- [Rust 官方文档](https://www.rust-lang.org/learn)