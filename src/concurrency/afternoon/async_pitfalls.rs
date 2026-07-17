// Day 5 Afternoon - Async 陷阱
// 练习来源：https://google.github.io/comprehensive-rust/zh-CN/concurrency/async-pitfalls.html

pub fn run() {
    println!("--- Async Pitfalls Exercises ---");

    // 练习1：阻塞执行器
    blocking_executor();

    // 练习2：异步任务取消
    async_cancellation();

    // 练习3：Pin 概念
    pin_concept();

    println!("--- Async Pitfalls Exercises Done ---\n");
}

/// 练习1：阻塞执行器
/// 在 async 函数中执行阻塞操作会阻塞整个执行器
fn blocking_executor() {
    println!("=== Blocking Executor ===");

    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        // 错误示范：在 async 中使用 std::thread::sleep（会阻塞执行器）
        // std::thread::sleep(std::time::Duration::from_secs(1));

        // 正确做法1：使用 tokio::time::sleep（非阻塞）
        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
        println!("  Used tokio::time::sleep (non-blocking)");

        // 正确做法2：使用 spawn_blocking 将阻塞操作放到专用线程池
        let result = tokio::task::spawn_blocking(|| {
            // 这里可以执行阻塞操作（如文件 I/O、CPU 密集计算）
            std::thread::sleep(std::time::Duration::from_millis(10));
            42
        })
        .await
        .unwrap();
        println!("  spawn_blocking result: {result}");
    });
    println!();
}

/// 练习2：异步任务取消
/// 当一个 Future 被 drop 时，它会被取消
fn async_cancellation() {
    println!("=== Async Cancellation ===");

    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        async fn long_task(id: u32) -> String {
            for i in 1..=5 {
                println!("  Task {id} step {i}");
                tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
            }
            format!("Task {id} completed")
        }

        // 使用 select! 只取第一个完成的，另一个会被取消
        tokio::select! {
            result = long_task(1) => {
                println!("  Winner: {result}");
            }
            result = long_task(2) => {
                println!("  Winner: {result}");
            }
        }

        // 注意：被取消的 Future 不会完成，但已经执行的部分不会回滚
        // 这就是为什么取消安全（cancellation safety）很重要
    });
    println!();
}

/// 练习3：Pin 概念
/// Pin 确保 Future 不会在内存中被移动
fn pin_concept() {
    println!("=== Pin Concept ===");

    // Pin 的主要用途：保护 Future 不被移动
    // Future 编译后可能包含自引用结构，移动会导致悬垂指针

    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        // Box::pin 将 Future 固定在堆上
        let future = async {
            println!("  Inside pinned future");
            "done"
        };

        let pinned_future = Box::pin(future);
        let result = pinned_future.await;
        println!("  Result: {result}");

        // Pin 也用于自引用数据结构
        // 例如 async 生成器和某些状态机
    });
    println!();
}
