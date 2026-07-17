// Day 5 Afternoon - Async 基础
// 练习来源：https://google.github.io/comprehensive-rust/zh-CN/concurrency/async.html

pub fn run() {
    println!("--- Async Basics Exercises ---");

    // 练习1：async/await 基本语法
    async_await_basics();

    // 练习2：Future 的概念
    future_concept();

    // 练习3：在 async 函数中使用 await
    await_usage();

    println!("--- Async Basics Exercises Done ---\n");
}

/// 练习1：async/await 基本语法
/// async fn 返回一个 Future，需要被执行器（executor）来驱动
fn async_await_basics() {
    println!("=== async/await Basics ===");

    // 定义一个 async 函数
    async fn greet() -> String {
        String::from("Hello from async function!")
    }

    // 使用 tokio 作为异步运行时来执行 Future
    let rt = tokio::runtime::Runtime::new().unwrap();
    let message = rt.block_on(greet());
    println!("  {message}\n");
}

/// 练习2：Future 的概念
/// Future 是一个可以被轮询（poll）的异步计算
fn future_concept() {
    println!("=== Future Concept ===");

    // 手动实现一个简单的 Future
    use std::future::Future;
    use std::pin::Pin;
    use std::task::{Context, Poll};

    struct SimpleFuture {
        polled: bool,
    }

    impl Future for SimpleFuture {
        type Output = &'static str;

        fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Self::Output> {
            if self.polled {
                Poll::Ready("Future completed!")
            } else {
                self.polled = true;
                println!("  Future polled for the first time");
                Poll::Ready("Future completed!") // 简化：直接返回 Ready
            }
        }
    }

    let rt = tokio::runtime::Runtime::new().unwrap();
    let result = rt.block_on(SimpleFuture { polled: false });
    println!("  Result: {result}\n");
}

/// 练习3：在 async 函数中使用 await
/// await 会暂停当前任务，让出执行权给其他任务
fn await_usage() {
    println!("=== await Usage ===");

    async fn fetch_data(id: u32) -> String {
        // 模拟异步操作
        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
        format!("Data from source {id}")
    }

    async fn process_all() {
        // 顺序执行：逐个 await
        let data1 = fetch_data(1).await;
        println!("  {data1}");

        let data2 = fetch_data(2).await;
        println!("  {data2}");

        let data3 = fetch_data(3).await;
        println!("  {data3}");
    }

    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(process_all());
    println!();
}
