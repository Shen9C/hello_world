// Day 5 Morning - 共享状态（Shared State）
// 练习来源：https://google.github.io/comprehensive-rust/zh-CN/concurrency/shared-state.html

use std::sync::{Arc, Mutex};
use std::thread;

pub fn run() {
    println!("--- Shared State Exercises ---");

    // 练习1：Mutex 基本使用
    basic_mutex();

    // 练习2：多线程计数器
    multi_thread_counter();

    // 练习3：Mutex + Arc 共享数据
    shared_data();

    // 练习4：死锁演示（避免）
    deadlock_aware();

    println!("--- Shared State Exercises Done ---\n");
}

/// 练习1：Mutex 基本使用
/// Mutex<T> 一次只允许一个线程访问内部数据
fn basic_mutex() {
    println!("=== Basic Mutex ===");

    let m = Mutex::new(5);

    {
        // lock() 获取锁，返回 MutexGuard
        let mut num = m.lock().unwrap();
        *num = 42;
        println!("  Value inside Mutex: {num}");
    } // MutexGuard 在这里被 drop，自动释放锁

    println!("  Value after releasing lock: {m:?}\n");
}

/// 练习2：多线程计数器
/// 提示：使用 Arc<Mutex<T>> 在线程间共享可变状态
fn multi_thread_counter() {
    println!("=== Multi-thread Counter ===");

    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for i in 0..10 {
        let counter_clone = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter_clone.lock().unwrap();
            *num += 1;
            println!("  Thread {i} incremented counter to {num}");
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("  Final counter value: {}\n", counter.lock().unwrap());
}

/// 练习3：使用 Mutex + Arc 共享复杂数据
fn shared_data() {
    println!("=== Shared Complex Data ===");

    let results: Arc<Mutex<Vec<i32>>> = Arc::new(Mutex::new(Vec::new()));
    let mut handles = vec![];

    for i in 0..5 {
        let results_clone = Arc::clone(&results);
        let handle = thread::spawn(move || {
            let value = i * i;
            let mut vec = results_clone.lock().unwrap();
            vec.push(value);
            println!("  Thread {i} pushed {value}");
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let final_results = results.lock().unwrap();
    println!("  All results: {final_results:?}\n");
}

/// 练习4：死锁意识
/// 提示：理解何时会死锁，如何避免
fn deadlock_aware() {
    println!("=== Deadlock Awareness ===");

    let lock_a = Arc::new(Mutex::new(1));
    let lock_b = Arc::new(Mutex::new(2));

    let a1 = Arc::clone(&lock_a);
    let b1 = Arc::clone(&lock_b);

    // 安全的做法：始终以相同的顺序获取锁
    let handle = thread::spawn(move || {
        let _a = a1.lock().unwrap();
        println!("  Thread 1 acquired lock_a");
        // 短暂延迟以增加死锁可能性（仅作演示）
        // 正式代码中应避免 sleep + 多锁模式
        let _b = b1.lock().unwrap();
        println!("  Thread 1 acquired lock_b");
    });

    let a2 = Arc::clone(&lock_a);
    let b2 = Arc::clone(&lock_b);

    let handle2 = thread::spawn(move || {
        // 按相同顺序获取锁（a 然后 b），避免死锁
        let _a = a2.lock().unwrap();
        println!("  Thread 2 acquired lock_a");
        let _b = b2.lock().unwrap();
        println!("  Thread 2 acquired lock_b");
    });

    handle.join().unwrap();
    handle2.join().unwrap();
    println!("  No deadlock! Both threads completed.\n");
}
