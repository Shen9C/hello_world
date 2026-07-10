pub fn run() {
    println!("\n--- Unsafe Rust Exercises ---");
    
    let mut x = 5;
    let raw_ptr = &mut x as *mut i32;
    
    unsafe {
        println!("Raw pointer value: {}", *raw_ptr);
        *raw_ptr = 10;
    }
    println!("x after unsafe mutation: {}", x);
    
    let slice = [1, 2, 3, 4, 5];
    let ptr = slice.as_ptr();
    
    unsafe {
        println!("First element via pointer: {}", *ptr);
        println!("Second element via pointer: {}", *ptr.add(1));
    }
    
    let mut v = vec![1, 2, 3];
    let ptr = v.as_mut_ptr();
    
    unsafe {
        ptr.offset(1).write(20);
    }
    println!("Vector after unsafe write: {:?}", v);
    
    let result = unsafe {
        dangerous_add(10, 20)
    };
    println!("dangerous_add(10, 20) = {}", result);
    
    let s = String::from("hello");
    let ptr = s.as_ptr();
    let len = s.len();
    
    unsafe {
        let s2 = String::from_raw_parts(ptr as *mut u8, len, len);
        println!("String from raw parts: {}", s2);
    }
    
    let numbers = [1, 2, 3, 4, 5];
    let sum = unsafe {
        let ptr = numbers.as_ptr();
        let len = numbers.len();
        let mut total = 0;
        for i in 0..len {
            total += *ptr.add(i);
        }
        total
    };
    println!("Sum via unsafe pointer: {}", sum);
}

unsafe fn dangerous_add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_unsafe_pointer() {
        let mut x = 10;
        let ptr = &mut x as *mut i32;
        
        unsafe {
            *ptr = 20;
        }
        
        assert_eq!(x, 20);
    }
    
    #[test]
    fn test_dangerous_add() {
        unsafe {
            assert_eq!(dangerous_add(2, 3), 5);
        }
    }
    
    #[test]
    fn test_pointer_arithmetic() {
        let arr = [1, 2, 3, 4, 5];
        let ptr = arr.as_ptr();
        
        unsafe {
            assert_eq!(*ptr, 1);
            assert_eq!(*ptr.add(2), 3);
            assert_eq!(*ptr.offset(4), 5);
        }
    }
}