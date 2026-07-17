// Day 5 Afternoon - Async 控制流
// 练习来源：https://google.github.io/comprehensive-rust/zh-CN/concurrency/async-control-flow.html

pub fn run() {
    println!("--- Async Control Flow Exercises ---");

    // 练习1：异步通道
    async_channels();

    // 练习2：Join - 并发执行多个 Future
    join_concurrent();

    // 练习3：Select - 等待第一个完成的 Future
    select_first();

    println!("--- Async Control Flow Exercises Done ---\n");
}

/// 练习1：异步通道
/// tokio 提供了异步版本的通道
fn async_channels() {
    println!("=== Async Channels ===");

    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let (tx, mut rx) = tokio::sync::mpsc::channel(32);

        // 生成一个异步任务发送数据
        let producer = tokio::spawn(async move {
            for i in 1..=5 {
                tx.send(format!("Message {i}")).await.unwrap();
                tokio::time::sleep(tokio::time::Duration::from_millis(5)).await;
            }
        });

        // 接收所有消息
        while let Some(message) = rx.recv().await {
            println!("  Received: {message}");
        }

        producer.await.unwrap();
    });
    println!();
}

/// 练习2：Join - 并发执行多个 Future
/// tokio::join! 同时启动多个 Future 并等待全部完成
fn join_concurrent() {
    println!("=== Join Concurrent ===");

    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        async fn task_a() -> &'static str {
            tokio::time::sleep(tokio::time::Duration::from_millis(20)).await;
            "Task A completed"
        }

        async fn task_b() -> &'static str {
            tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
            "Task B completed"
        }

        async fn task_c() -> &'static str {
            tokio::time::sleep(tokio::time::Duration::from_millis(15)).await;
            "Task C completed"
        }

        // 并发执行所有任务
        let (a, b, c) = tokio::join!(task_a(), task_b(), task_c());
        println!("  {a}");
        println!("  {b}");
        println!("  {c}");
    });
    println!();
}

/// 练习3：Select - 等待第一个完成的 Future
/// tokio::select! 同时等待多个 Future，但只处理第一个完成的
fn select_first() {
    println!("=== Select First ===");

    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        async fn fast_operation() -> &'static str {
            tokio::time::sleep(tokio::time::Duration::from_millis(5)).await;
            "Fast operation won!"
        }

        async fn slow_operation() -> &'static str {
            tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
            "Slow operation won!"
        }

        // 选择第一个完成的
        tokio::select! {
            result = fast_operation() => {
                println!("  {result}");
            }
            result = slow_operation() => {
                println!("  {result}");
            }
        }
    });
    println!();
}
