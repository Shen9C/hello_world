# Day 5 教程：Rust 并发编程

欢迎来到 Rust 学习的第五天！今天我们深入学习 Rust 最强大的特性之一——并发编程。Rust 的类型系统能在编译时捕获许多并发 bug，这就是所谓的"无畏并发"（Fearless Concurrency）。

---

## 上午课程：传统并发

### 1. 线程（Threads）

线程是并发的基本单位。Rust 通过标准库提供了操作系统级别的线程支持。

查看练习文件：[threads.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/concurrency/morning/threads.rs)

**基本线程操作：**

```rust
use std::thread;

fn main() {
    let handle = thread::spawn(|| {
        for i in 1..=5 {
            println!("Spawned thread: {i}");
        }
    });

    for i in 1..=5 {
        println!("Main thread: {i}");
    }

    // 必须等待线程完成，否则主线程结束时子线程也会被终止
    handle.join().unwrap();
}
```

**关键点：**
- `thread::spawn` 返回 `JoinHandle`
- `.join()` 阻塞当前线程，直到子线程完成
- 所有线程都是守护线程（daemon），主线程退出时会被终止
- 使用 `move` 关键字将变量所有权转移到线程中

**从线程返回值：**

```rust
let handle = thread::spawn(|| {
    let mut sum = 0;
    for i in 1..=1000 { sum += i; }
    sum  // 闭包的返回值
});

let result = handle.join().unwrap();  // Result<T, E>
```

**作用域线程（Scoped Threads）：**

Rust 1.63 引入的 `thread::scope` 允许线程借用当前栈上的数据：

```rust
let data = vec![1, 2, 3];
thread::scope(|s| {
    s.spawn(|| println!("{:?}", data));  // 可以安全借用
});
```

---

### 2. 通道（Channels）

通道是线程间通信的管道，实现了消息传递模式。

查看练习文件：[channels.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/concurrency/morning/channels.rs)

**基本通道：**

```rust
use std::sync::mpsc;
use std::thread;

let (tx, rx) = mpsc::channel();

thread::spawn(move || {
    tx.send("Hello!").unwrap();
});

let msg = rx.recv().unwrap();
```

**通道类型：**
- `mpsc::channel()` - 无界异步通道（多生产者，单消费者）
- `mpsc::sync_channel(n)` - 有界同步通道（缓冲区大小为 n）
- `Sender<T>` - 可以 clone，支持多个生产者
- `Receiver<T>` - 不可 clone，只有一个消费者

**使用迭代器接收：**

```rust
for msg in rx {
    println!("{msg}");
}
```

---

### 3. Send 和 Sync

这两个标记特征（marker traits）决定了类型是否可以安全地跨线程使用。

查看练习文件：[send_sync.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/concurrency/morning/send_sync.rs)

**Send：** 如果类型可以安全地**移动**到另一个线程，则实现了 `Send`
- 几乎所有类型都是 `Send`，除了 `Rc<T>`
- 需要跨线程共享时，使用 `Arc<T>` 替代 `Rc<T>`

**Sync：** 如果类型可以安全地被多个线程**引用**（`&T`），则实现了 `Sync`
- `Arc<T>`、`Mutex<T>`、`RwLock<T>` 都是 `Sync`
- `Rc<T>`、`Cell<T>`、`RefCell<T>` 不是 `Sync`

```rust
// ✅ 安全：Arc 实现了 Send + Sync
use std::sync::Arc;
let data = Arc::new(vec![1, 2, 3]);
thread::spawn(move || println!("{data:?}"));

// ❌ 不安全：Rc 没有实现 Send
// let rc = Rc::new(5);
// thread::spawn(move || println!("{rc}"));
```

---

### 4. 共享状态（Shared State）

除了消息传递，线程还可以通过共享内存通信。

查看练习文件：[shared_state.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/concurrency/morning/shared_state.rs)

**Mutex（互斥锁）：**

```rust
use std::sync::{Arc, Mutex};
use std::thread;

let counter = Arc::new(Mutex::new(0));
let mut handles = vec![];

for _ in 0..10 {
    let counter = Arc::clone(&counter);
    let handle = thread::spawn(move || {
        let mut num = counter.lock().unwrap();
        *num += 1;
    });
    handles.push(handle);
}

for handle in handles { handle.join().unwrap(); }
println!("Result: {}", *counter.lock().unwrap()); // 10
```

**Arc（原子引用计数）：**
- `Rc<T>` 是单线程引用计数，不能跨线程
- `Arc<T>` 是原子操作的引用计数，线程安全

**死锁防范：**
- 始终以相同的顺序获取多个锁
- 尽量减少锁的持有时间
- 使用 `try_lock()` 避免阻塞

---

## 下午课程：异步并发

### 5. Async 基础

Rust 的异步编程基于 `async/await` 语法和 `Future` 特征。

查看练习文件：[async_basics.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/concurrency/afternoon/async_basics.rs)

**async/await 语法：**

```rust
async fn fetch_data() -> String {
    // 模拟异步操作
    tokio::time::sleep(Duration::from_millis(100)).await;
    String::from("data")
}
```

**Future 特征：**

```rust
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

- `Poll::Ready(value)` - Future 已完成
- `Poll::Pending` - Future 尚未完成，稍后需要再次轮询

**异步运行时（Runtime）：**

Rust 标准库不包含异步运行时，需要使用第三方库。最流行的是 **Tokio**：

```rust
let rt = tokio::runtime::Runtime::new().unwrap();
rt.block_on(async {
    // 异步代码
});
```

---

### 6. Async 控制流

查看练习文件：[async_control_flow.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/concurrency/afternoon/async_control_flow.rs)

**Join - 并发执行：**

```rust
let (a, b, c) = tokio::join!(task_a(), task_b(), task_c());
// 三个任务并发执行，等待全部完成
```

**Select - 竞争执行：**

```rust
tokio::select! {
    result = operation_a() => handle_a(result),
    result = operation_b() => handle_b(result),
}
// 只处理第一个完成的操作，其他被取消
```

**异步通道：**

```rust
let (tx, mut rx) = tokio::sync::mpsc::channel(32);
tokio::spawn(async move {
    tx.send("hello").await.unwrap();
});
let msg = rx.recv().await.unwrap();
```

---

### 7. Async 陷阱

查看练习文件：[async_pitfalls.rs](file:///e:/33_Coding_other/830_Coding_self/practice_700_rust/hello_world/src/concurrency/afternoon/async_pitfalls.rs)

**阻塞执行器：**

在 async 函数中使用 `std::thread::sleep` 会阻塞整个执行器！

```rust
// ❌ 错误：阻塞执行器
async fn bad() {
    std::thread::sleep(Duration::from_secs(1));  // 阻塞所有任务
}

// ✅ 正确：使用非阻塞版本
async fn good() {
    tokio::time::sleep(Duration::from_secs(1)).await;  // 让出执行权
}

// ✅ 也正确：将阻塞操作放到专用线程池
async fn also_good() {
    tokio::task::spawn_blocking(|| {
        std::thread::sleep(Duration::from_secs(1));
    }).await.unwrap();
}
```

**取消安全（Cancellation Safety）：**

当 `Future` 被 drop 时会被取消，已执行的部分不会回滚：

```rust
tokio::select! {
    _ = long_operation() => { /* 可能被取消 */ }
    _ = timeout() => { /* 另一个被取消 */ }
}
```

需要确保操作在取消时不会留下不一致状态。

**Pin：**

异步函数编译后会产生自引用结构体，需要 `Pin` 确保它们不被移动：

```rust
let future = Box::pin(async { 42 });
```

---

## 今日总结

今天我们学习了：

1. **线程** - thread::spawn、JoinHandle、move 语义、scoped threads
2. **通道** - mpsc 通道、多生产者、有界通道
3. **Send & Sync** - 类型安全跨线程使用的保障
4. **共享状态** - Mutex、Arc、死锁防范
5. **Async 基础** - async/await、Future、Tokio 运行时
6. **Async 控制流** - join!、select!、异步通道
7. **Async 陷阱** - 阻塞执行器、取消安全、Pin

---

## 与其他课程的衔接

本课程是 Comprehensive Rust 的**进阶专题**，在 4 天基础课程之后学习。课程还包括：

- **Android 开发** - 在 Android 平台使用 Rust（需要 Android SDK）
- **Chromium 开发** - 在 Chromium 浏览器中使用 Rust
- **裸机开发** - 在没有操作系统的环境下运行 Rust（嵌入式开发）

---

## 作业

1. 编写一个简单的多线程下载模拟器，使用通道汇报进度
2. 使用 `Arc<Mutex<>>` 实现一个线程安全的银行账户系统
3. 使用 tokio 编写一个异步 HTTP 客户端（提示：使用 reqwest crate）
4. 实现一个生产者-消费者模式，使用有界通道控制缓冲区大小
5. 使用 `tokio::select!` 实现一个带有超时的异步操作

完成后运行 `cargo run --bin concurrency-morning` 和 `cargo run --bin concurrency-afternoon` 查看效果！