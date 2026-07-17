# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased]

### Added

- 新增 Day 5 并发编程课程（进阶专题）
  - 上午：线程（Threads）、通道（Channels）、Send & Sync、共享状态（Shared State）
  - 下午：Async 基础、Async 控制流（Join/Select）、Async 陷阱
- 添加 tokio 异步运行时依赖
- 创建并发课程教程文档（day5-concurrency-tutorial.md）
- 更新 README.md 课程大纲和运行说明

- 新增惯用 Rust 课程（进阶专题）
  - API 设计基础（文档注释、命名约定、常用 trait）
  - 类型系统利用（Newtype、RAII、扩展 trait、类型状态模式）
  - 多态（trait vs 继承、dyn Trait、泛型、密封 trait）
- 新增 Unsafe 深入课程（进阶专题）
  - unsafe 入门（裸指针、unsafe 函数/trait、联合体）
  - 安全前置条件（空指针、对齐、语义约束）
  - 内存生命周期与初始化（MaybeUninit）
  - Pin（Pin、Unpin、PhantomPinned）
  - FFI（extern "C"、repr(C)、安全包装器）
- 创建惯用 Rust 教程文档（idiomatic-tutorial.md）
- 创建 Unsafe 深入教程文档（unsafe-deep-dive-tutorial.md）

- 项目初始化：基于 Google Comprehensive Rust 课程的学习项目
- 创建完整的 4 天课程练习文件结构
- Day 1：Hello World、类型和值、控制流基础、元组和数组、引用、用户定义类型
- Day 2：模式匹配、方法和特征、泛型、标准库类型和特征
- Day 3：内存管理、智能指针、借用、生命周期
- Day 4：迭代器、模块、测试、错误处理、不安全 Rust
- 配置 Rust 质量门禁（cargo clippy、cargo test）
- 更新 README.md 包含项目结构和运行说明

### Changed

- 更新 AGENTS.md 配置 Rust 技术栈的质量门禁

### Removed

- 移除 Python 项目配置相关文件