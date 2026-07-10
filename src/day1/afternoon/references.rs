pub fn run() {
    println!("\n--- References Exercises ---");
    
    let x = 42;
    let r = &x;
    println!("x = {}, r = {}", x, *r);
    
    let mut y = 100;
    let r_mut = &mut y;
    *r_mut = 200;
    println!("y after mutation: {}", y);
    
    let s = String::from("hello");
    let len = calculate_length(&s);
    println!("Length of '{}' is {}", s, len);
    
    let mut t = String::from("world");
    append_exclamation(&mut t);
    println!("After append: {}", t);
    
    let a = 10;
    let b = 20;
    let larger = find_larger(&a, &b);
    println!("Larger of {} and {} is {}", a, b, larger);
}

fn calculate_length(s: &String) -> usize {
    s.len()
}

fn append_exclamation(s: &mut String) {
    s.push_str("!");
}

fn find_larger<'a>(a: &'a i32, b: &'a i32) -> &'a i32 {
    if *a > *b { a } else { b }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_shared_reference() {
        let x = 42;
        let r = &x;
        assert_eq!(*r, 42);
    }
    
    #[test]
    fn test_exclusive_reference() {
        let mut y = 10;
        {
            let r = &mut y;
            *r = 20;
        }
        assert_eq!(y, 20);
    }
    
    #[test]
    fn test_calculate_length() {
        let s = String::from("test");
        assert_eq!(calculate_length(&s), 4);
    }
}