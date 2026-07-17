// Day 5 Morning - 通道（Channels）
// 练习来源：https://google.github.io/comprehensive-rust/zh-CN/concurrency/channels.html

use std::sync::mpsc;
use std::thread;

pub fn run() {
    println!("--- Channels Exercises ---");

    // 练习1：基本通道
    basic_channel();

    // 练习2：多生产者
    multiple_producers();

    // 练习3：有界通道
    bounded_channel();

    // 练习4：多线程计算
    parallel_computation();

    println!("--- Channels Exercises Done ---\n");
}

/// 练习1：基本通道
/// 提示：mpsc::channel() 创建一对 Sender/Receiver
fn basic_channel() {
    println!("=== Basic Channel ===");

    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let message = String::from("Hello from spawned thread!");
        tx.send(message).unwrap();
        // println!("{}", message); // 错误：所有权已经移动到通道
    });

    // recv() 阻塞直到收到消息
    let received = rx.recv().unwrap();
    println!("  Received: {received}\n");
}

/// 练习2：多生产者
/// 提示：使用 tx.clone() 创建多个发送者
fn multiple_producers() {
    println!("=== Multiple Producers ===");

    let (tx, rx) = mpsc::channel();

    // 克隆发送者给第一个线程
    let tx1 = tx.clone();
    thread::spawn(move || {
        for i in 1..=3 {
            tx1.send(format!("Producer 1: item {i}")).unwrap();
            thread::sleep(std::time::Duration::from_millis(10));
        }
    });

    // 第二个线程使用原始发送者
    thread::spawn(move || {
        for i in 1..=3 {
            tx.send(format!("Producer 2: item {i}")).unwrap();
            thread::sleep(std::time::Duration::from_millis(10));
        }
    });

    // 接收所有消息（当所有发送者被丢弃时，rx 会结束）
    for received in rx {
        println!("  {received}");
    }
    println!();
}

/// 练习3：有界通道
/// 提示：mpsc::sync_channel(bound) 创建有界通道
fn bounded_channel() {
    println!("=== Bounded Channel ===");

    // 缓冲区大小为 3
    let (tx, rx) = mpsc::sync_channel(3);

    thread::spawn(move || {
        for i in 1..=6 {
            println!("  Sending item {i}...");
            tx.send(i).unwrap();
            println!("  Item {i} sent");
        }
    });

    // 模拟消费者较慢
    for received in rx {
        println!("  Received: {received}");
        thread::sleep(std::time::Duration::from_millis(20));
    }
    println!();
}

/// 练习4：使用通道进行多线程计算
/// 提示：将任务分配给多个线程，通过通道汇总结果
fn parallel_computation() {
    println!("=== Parallel Computation ===");

    let (tx, rx) = mpsc::channel();
    let numbers: Vec<i32> = (1..=20).collect();

    // 将数字分成两半，分别计算
    let mid = numbers.len() / 2;
    let first_half = numbers[..mid].to_vec();
    let second_half = numbers[mid..].to_vec();

    let tx1 = tx.clone();
    thread::spawn(move || {
        let sum: i32 = first_half.iter().sum();
        tx1.send(("first half", sum)).unwrap();
    });

    let tx2 = tx.clone();
    thread::spawn(move || {
        let sum: i32 = second_half.iter().sum();
        tx2.send(("second half", sum)).unwrap();
    });

    // 等待所有结果
    drop(tx); // 丢弃原始发送者
    let mut total = 0;
    for (label, sum) in rx {
        println!("  {label} sum: {sum}");
        total += sum;
    }
    println!("  Total sum: {total}\n");
}
