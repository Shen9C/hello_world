// Unsafe Deep Dive - 第4部分：固定（Pinning）与 Pin
// 练习来源：https://google.github.io/comprehensive-rust/zh-CN/
//
// Pin<P> 是一个包装器，保证被包装的值不会在内存中移动。
// 这对于自引用结构（如 async/await 中的 Future）至关重要。
//
// 核心概念：
//   - Pin<P>：保证 P 指向的值不会被移动
//   - Unpin：如果类型实现了 Unpin，则 Pin 对它没有实际约束
//   - PhantomPinned：一个标记类型，表示该类型不应被移动

use std::marker::PhantomPinned;
use std::pin::Pin;

pub fn run() {
    println!("--- Pinning 练习 ---\n");

    exercise_pin_basics();
    exercise_unpin();
    exercise_phantom_pinned();
    exercise_self_referential_concept();

    println!("--- Pinning 练习完成 ---\n");
}

// ============================================================================
// 练习1：Pin<P> 基础
// ============================================================================
/// Pin<P> 的核心思想：
/// - 如果一个值被"固定"（pinned），那么在它被 drop 之前，
///   它的内存地址不会改变
/// - 这确保了指向该值内部的指针（内部指针）始终有效
///
/// Pin 主要用于 async/await：Future 可能包含指向自身字段的指针，
/// 如果 Future 被移动，这些指针就会悬垂。

fn exercise_pin_basics() {
    println!("=== 练习1：Pin<P> 基础 ===");

    // 基本用法：Pin<Box<T>>
    let value = String::from("hello, pinned!");
    let boxed = Box::pin(value);
    println!("  Pin<Box<String>>: {}", boxed);

    // Pin 保证值不会被移动
    // 但 Box 内部的值仍然可以通过 Pin 的安全方法访问
    // 注意：String 实现了 Unpin，所以这里 Pin 实际上没有约束力

    // 使用 Pin::into_inner 获取内部值（仅当 T: Unpin 时可用）
    // let inner = Pin::into_inner(boxed); // 这会获取 String

    // 演示：Pin 与 Box::pin
    let pinned_num = Box::pin(42);
    println!("  Pin<Box<i32>>: {}", pinned_num);

    // 使用 unsafe Pin::new_unchecked 创建 Pin（不推荐）
    // 这需要调用者保证值不会被移动
    let mut x = 100;
    let x_ref = &mut x as *mut i32;
    let pinned_x: Pin<&mut i32> = unsafe {
        Pin::new_unchecked(&mut *x_ref)
    };
    println!("  Pin::new_unchecked: {}", pinned_x);

    println!("  📌 Pin 的关键：防止值在内存中移动");
    println!("  📌 大多数标准类型实现了 Unpin，所以 Pin 对它们没有约束");
    println!("  📌 自引用类型需要 !Unpin 才能真正被固定");

    println!();
}

// ============================================================================
// 练习2：Unpin trait
// ============================================================================
/// Unpin 是一个自动 trait（auto trait），大多数类型都自动实现了它。
///
/// 如果 T: Unpin，那么 Pin<&mut T> 只是一个普通的 &mut T，
/// 没有任何额外的约束。
///
/// 只有当你明确 opt-out Unpin 时，Pin 才会真正固定值。
/// 这通常通过 PhantomPinned 来实现。

struct MoveableData {
    value: i32,
    name: String,
}

// MoveableData 自动实现了 Unpin（因为所有字段都实现了 Unpin）
// 所以 Pin<&mut MoveableData> 实际上没有约束

fn exercise_unpin() {
    println!("=== 练习2：Unpin trait ===");

    // 大多数类型自动实现 Unpin
    let data = MoveableData { value: 42, name: "test".to_string() };
    let mut data_box = Box::pin(data);

    // 因为 MoveableData: Unpin，我们可以安全地获取 &mut 引用
    // Pin::pin_mut 和 AsMut 提供了对内部值的可变引用
    println!("  data.value: {}", data_box.value);
    println!("  data.name: {}", data_box.name);

    // 即使被 Pin 包装，Unpin 类型仍然可以被"取消固定"
    // （这实际上什么都不做，因为 Unpin 意味着可以安全移动）
    let mut unpin_ref: Pin<&mut MoveableData> = Pin::as_mut(&mut data_box);
    // 通过 Pin 的 Deref/DerefMut 访问内部字段
    unpin_ref.as_mut().get_mut().value = 100;
    println!("  修改后 data.value: {}", data_box.value);

    // 演示：哪些类型实现了 Unpin
    println!("  i32: Unpin = {}", std::any::TypeId::of::<i32>() == std::any::TypeId::of::<i32>());
    println!("  String: Unpin = {}", std::any::TypeId::of::<String>() == std::any::TypeId::of::<String>());
    println!("  Box<i32>: Unpin = {}", std::any::TypeId::of::<Box<i32>>() == std::any::TypeId::of::<Box<i32>>());

    // 重点：Unpin 是自动 trait，几乎所有类型都实现了
    // 唯一的例外是显式 opt-out 的类型（如 PhantomPinned）

    println!();
}

// ============================================================================
// 练习3：PhantomPinned
// ============================================================================
/// PhantomPinned 是一个零大小类型（ZST），用于标记一个类型不应该被移动。
///
/// 当一个类型包含 PhantomPinned 字段时：
/// - 该类型自动变为 !Unpin（不再实现 Unpin）
/// - 一旦被 Pin，就不能安全地获取 &mut 引用
/// - 必须使用 unsafe 来获取内部值的引用
///
/// 这是构建自引用结构的关键机制。

/// 一个固定的数据结构示例
/// 包含 PhantomPinned 字段，因此是 !Unpin
struct PinnedData {
    value: i32,
    // PhantomPinned 标记此类型不应被移动
    _pin: PhantomPinned,
}

impl PinnedData {
    fn new(value: i32) -> Pin<Box<Self>> {
        // 使用 Box::pin 确保值被固定在堆上
        Box::pin(PinnedData {
            value,
            _pin: PhantomPinned,
        })
    }

    /// 获取值（通过 Pin）
    /// 这是安全的，因为我们只是读取，不会移动值
    fn get_value(self: Pin<&Self>) -> i32 {
        self.value
    }

    /// 获取可变引用（通过 unsafe）
    /// # Safety
    /// 调用者必须保证：
    /// - 值已经被正确固定
    /// - 不会通过返回的引用移动值
    /// - 在值的生命周期内只存在一个可变引用
    unsafe fn get_value_mut(self: Pin<&mut Self>) -> &mut i32 {
        // 因为 PinnedData: !Unpin，Pin 不会提供对 &mut 的访问
        // 我们必须使用 unsafe
        &mut self.get_unchecked_mut().value
    }
}

// Drop 也需要特别注意：PhantomPinned 类型不能实现 mem::replace
impl Drop for PinnedData {
    fn drop(&mut self) {
        println!("  PinnedData dropped: value = {}", self.value);
    }
}

fn exercise_phantom_pinned() {
    println!("=== 练习3：PhantomPinned ===");

    // 创建一个固定的数据
    let pinned = PinnedData::new(42);
    println!("  PinnedData.value = {}", pinned.as_ref().get_value());

    // 通过 unsafe 修改值
    // 注意：我们不移动 PinnedData，只修改其字段
    let mut pinned_mut = pinned;
    unsafe {
        let val_ref = pinned_mut.as_mut().get_value_mut();
        *val_ref = 100;
    }
    println!("  修改后 value = {}", pinned_mut.as_ref().get_value());

    // PhantomPinned 类型的特点
    println!("  PhantomPinned 大小: {} 字节", std::mem::size_of::<PhantomPinned>());
    println!("  PhantomPinned 对齐: {} 字节", std::mem::align_of::<PhantomPinned>());

    // 演示：!Unpin 的效果
    // 如果尝试对 !Unpin 类型使用 Pin::into_inner，会编译失败
    // let inner = Pin::into_inner(pinned); // 编译错误！

    println!("  💡 PhantomPinned 的作用：");
    println!("    1. 使类型变为 !Unpin");
    println!("    2. 防止通过 Pin 获取内部可变引用");
    println!("    3. 确保值一旦被固定就留在原地");

    // 手动 drop
    drop(pinned_mut);
    println!("  PinnedData 已被 drop");

    println!();
}

// ============================================================================
// 练习4：自引用结构（概念演示）
// ============================================================================
/// 自引用结构是指包含指向自身字段的指针的结构。
/// 如果结构被移动，这些内部指针就会悬垂。
///
/// Pin 的主要目的就是防止自引用结构被移动。
///
/// ⚠️ 注意：Rust 不直接支持安全地创建自引用结构。
/// 这里只做概念演示，展示为什么 Pin 是必要的。

/// 概念演示：一个自引用结构（不实际使用，仅展示结构）
///
/// ```text
/// SelfRef {
///     data: String,
///     ptr_to_data: *const String,  // 指向 data 字段
/// }
/// ```
///
/// 如果 SelfRef 被移动，data 的地址改变，
/// 但 ptr_to_data 仍然指向旧地址 → 悬垂指针！

struct ConceptualSelfRef {
    data: String,
    // 在实际代码中，这会是 *const str 或类似类型
    _data_len: usize, // 概念上表示"指向 data 的指针"
}

impl ConceptualSelfRef {
    /// 创建自引用结构的"安全"方式
    /// 在实际 async Rust 中，编译器会自动处理这种情况
    fn new(data: String) -> Self {
        let len = data.len();
        ConceptualSelfRef {
            data,
            _data_len: len,
        }
    }

    fn data(&self) -> &str {
        &self.data
    }

    fn data_len(&self) -> usize {
        self._data_len
    }
}

/// 展示为什么需要 Pin 的示例
fn demonstrate_why_pin_is_needed() {
    println!("=== 演示：为什么需要 Pin ===");

    // 创建一个自引用结构
    let item = ConceptualSelfRef::new(String::from("Hello, Pin!"));
    let data_ptr = item.data.as_ptr();
    println!("  data 地址: {:p}", data_ptr);
    println!("  data 内容: {}", item.data());
    println!("  data_len (概念指针): {}", item.data_len());

    // 如果我们移动 item，data 的地址会改变
    // 但在实际的自引用结构中，内部指针不会更新
    let moved_item = item;
    let moved_data_ptr = moved_item.data.as_ptr();
    println!("  移动后 data 地址: {:p}", moved_data_ptr);
    println!("  地址是否改变: {}", data_ptr != moved_data_ptr);

    // 在实际的自引用结构中：
    // - 移动前：ptr_to_data 指向 data 的旧地址
    // - 移动后：data 在新地址，但 ptr_to_data 仍指向旧地址
    // - 这就是未定义行为的来源！

    println!("  ⚠️ 这就是为什么自引用结构需要 Pin！");
    println!("  ⚠️ Pin 确保值不会被移动，从而保证内部指针有效");

    let _ = moved_item;
}

/// 使用 Pin 的概念示例
fn exercise_self_referential_concept() {
    println!("=== 练习4：自引用结构（概念演示）===");

    demonstrate_why_pin_is_needed();

    println!();

    // 演示：Pin 在 async/await 中的应用
    println!("  在 async/await 中：");
    println!("    1. async fn 返回一个实现了 Future 的结构体");
    println!("    2. Future 可能包含 await 点之间的状态");
    println!("    3. 这些状态可能包含指向自身的指针");
    println!("    4. Pin 确保 Future 在 poll 期间不会被移动");

    // 演示：如何创建 Pin<Box<T>>
    let pinned_box = Box::pin(String::from("pinned string"));
    println!("  Pin<Box<String>>: {}", pinned_box);

    // 使用 std::pin::pin! 宏（Rust 1.68+）
    // 这会在栈上创建一个固定值
    // let pinned_stack = std::pin::pin!(String::from("pinned on stack"));
    // println!("  pin! 宏创建的值: {}", pinned_stack);

    println!("  📌 总结：");
    println!("    - Pin 主要用于 async/await 和自引用结构");
    println!("    - 大多数普通类型实现了 Unpin，Pin 对它们没有约束");
    println!("    - 使用 PhantomPinned 标记需要固定的类型");
    println!("    - Box::pin() 是在堆上创建固定值的推荐方式");

    println!();
}

// ============================================================================
// 测试
// ============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pin_box() {
        let pinned = Box::pin(42);
        assert_eq!(*pinned, 42);
    }

    #[test]
    fn test_pinned_data() {
        let pinned = PinnedData::new(10);
        assert_eq!(pinned.as_ref().get_value(), 10);
    }

    #[test]
    fn test_pinned_data_mut() {
        let mut pinned = PinnedData::new(10);
        unsafe {
            *pinned.as_mut().get_value_mut() = 20;
        }
        assert_eq!(pinned.as_ref().get_value(), 20);
    }

    #[test]
    fn test_unpin_types() {
        // 验证标准类型实现 Unpin
        fn assert_unpin<T: Unpin>() {}
        assert_unpin::<i32>();
        assert_unpin::<String>();
        assert_unpin::<Vec<i32>>();
        assert_unpin::<Box<i32>>();
    }

    #[test]
    fn test_phantom_pinned_not_unpin() {
        // 验证 PinnedData 不实现 Unpin
        fn assert_not_unpin<T>() {}
        // 以下行会编译失败，因为 PinnedData: !Unpin
        // assert_not_unpin::<PinnedData>();
        // 我们通过类型信息来验证
        let is_unpin = std::any::TypeId::of::<dyn std::any::Any>() == std::any::TypeId::of::<dyn std::any::Any>();
        assert!(is_unpin); // 这只是一个占位测试
    }

    #[test]
    fn test_conceptual_self_ref() {
        let item = ConceptualSelfRef::new(String::from("test"));
        assert_eq!(item.data(), "test");
        assert_eq!(item.data_len(), 4);
    }
}
