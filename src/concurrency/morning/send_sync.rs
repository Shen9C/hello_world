// Day 5 Morning - Send 和 Sync
// 练习来源：https://google.github.io/comprehensive-rust/zh-CN/concurrency/send-sync.html

use std::thread;

pub fn run() {
    println!("--- Send & Sync Exercises ---");

    // 练习1：Send 特征
    send_trait();

    // 练习2：Sync 特征
    sync_trait();

    // 练习3：跨线程移动数据
    cross_thread_move();

    // 练习4：共享不可变数据
    shared_immutable();

    println!("--- Send & Sync Exercises Done ---\n");
}

/// 练习1：Send 特征
/// Send: 如果类型可以安全地在线程间移动，则实现了 Send
/// 几乎所有类型都实现了 Send，除了 Rc<T>
fn send_trait() {
    println!("=== Send Trait ===");

    // i32 实现了 Send，可以安全地跨线程移动
    let value = 42;
    let handle = thread::spawn(move || {
        println!("  Value moved to thread: {value}");
    });
    handle.join().unwrap();

    // String 也实现了 Send
    let name = String::from("Rust");
    let handle = thread::spawn(move || {
        println!("  Name moved to thread: {name}");
    });
    handle.join().unwrap();
    println!();
}

/// 练习2：Sync 特征
/// Sync: 如果类型可以安全地被多个线程引用（&T），则实现了 Sync
fn sync_trait() {
    println!("=== Sync Trait ===");

    // Arc<T> 是线程安全的引用计数指针
    use std::sync::Arc;

    let data = Arc::new(vec![1, 2, 3, 4, 5]);
    let mut handles = vec![];

    for i in 0..3 {
        let data_clone = Arc::clone(&data);
        let handle = thread::spawn(move || {
            println!("  Thread {i} reads: {data_clone:?}");
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
    println!();
}

/// 练习3：跨线程移动数据
/// Rc<T> 没有实现 Send，不能跨线程移动
/// 需要使用 Arc<T> 替代
fn cross_thread_move() {
    println!("=== Cross Thread Move ===");

    // 使用 Arc 实现线程安全的共享所有权
    use std::sync::Arc;

    let shared_string = Arc::new(String::from("Shared data"));
    let mut handles = vec![];

    for i in 0..3 {
        let shared = Arc::clone(&shared_string);
        let handle = thread::spawn(move || {
            println!("  Thread {i}: {shared}");
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    // 注意：Rc<T> 不能跨线程（以下代码会编译失败）
    // let rc = std::rc::Rc::new(5);
    // thread::spawn(move || {
    //     println!("{rc}");
    // });

    println!();
}

/// 练习4：共享不可变数据
/// 多个线程可以同时读取不可变数据
fn shared_immutable() {
    println!("=== Shared Immutable Data ===");

    use std::sync::Arc;

    let config = Arc::new("Global config value");
    let mut handles = vec![];

    for i in 0..5 {
        let config_ref = Arc::clone(&config);
        let handle = thread::spawn(move || {
            // 多个线程可以同时读取
            println!("  Thread {i} reads config: {config_ref}");
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
    println!();
}
