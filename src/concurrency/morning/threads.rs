// Day 5 Morning - 线程（Threads）
// 练习来源：https://google.github.io/comprehensive-rust/zh-CN/concurrency/threads.html

use std::thread;
use std::time::Duration;

pub fn run() {
    println!("--- Threads Exercises ---");

    // 练习1：基本线程创建与等待
    plain_threads();

    // 练习2：线程返回值
    thread_return_value();

    // 练习3：线程捕获变量
    thread_capture();

    // 练习4：作用域线程（Scoped Threads）
    scoped_threads();

    println!("--- Threads Exercises Done ---\n");
}

/// 练习1：基本线程创建与等待
/// 提示：thread::spawn 返回一个 JoinHandle，使用 .join() 等待线程完成
fn plain_threads() {
    println!("=== Plain Threads ===");

    // 使用 thread::spawn 创建一个新线程
    let handle = thread::spawn(|| {
        for i in 1..=5 {
            println!("  Spawned thread: {i}");
            thread::sleep(Duration::from_millis(5));
        }
    });

    // 主线程也做些事情
    for i in 1..=5 {
        println!("  Main thread: {i}");
        thread::sleep(Duration::from_millis(5));
    }

    // 等待子线程完成
    handle.join().unwrap();
    println!("All threads finished!\n");
}

/// 练习2：线程返回值
/// 提示：闭包可以返回值，join() 返回 Result<T>
fn thread_return_value() {
    println!("=== Thread Return Value ===");

    let handle = thread::spawn(|| {
        let mut sum = 0u64;
        for i in 1..=1_000_000 {
            sum += i;
        }
        sum // 返回计算结果
    });

    // join() 返回 Result<T, Box<dyn Any>>
    let result = handle.join().unwrap();
    println!("Sum from spawned thread: {result}\n");
}

/// 练习3：线程捕获变量
/// 提示：在闭包中捕获外部变量需要使用 move 关键字
fn thread_capture() {
    println!("=== Thread Capture ===");

    let message = String::from("Hello from captured variable!");

    // 使用 move 将 message 的所有权转移到线程中
    let handle = thread::spawn(move || {
        println!("  Thread says: {message}");
    });

    // println!("{}", message); // 这行会报错：value used after move
    handle.join().unwrap();
    println!();
}

/// 练习4：作用域线程
/// 提示：thread::scope 创建的线程可以借用当前栈上的数据
fn scoped_threads() {
    println!("=== Scoped Threads ===");

    let mut data = vec![1, 2, 3, 4, 5];

    thread::scope(|s| {
        // 创建多个线程来处理数据的不同部分
        let handle1 = s.spawn(|| {
            let sum: i32 = data.iter().sum();
            println!("  Thread 1 computed sum: {sum}");
        });

        let handle2 = s.spawn(|| {
            let count = data.len();
            println!("  Thread 2 computed count: {count}");
        });

        handle1.join().unwrap();
        handle2.join().unwrap();
    });

    // 线程结束后，可以安全修改 data
    data.push(6);
    println!("  Data after scoped threads: {data:?}\n");
}
