pub fn run() {
    println!("\n--- Memory Management Exercises ---");
    
    let s1 = String::from("hello");
    let s2 = s1;
    println!("s2: {}", s2);
    
    let s3 = String::from("world");
    let s4 = s3.clone();
    println!("s3: {}, s4: {}", s3, s4);
    
    let x = 5;
    let y = x;
    println!("x: {}, y: {}", x, y);
    
    let s = String::from("hello");
    takes_ownership(s);
    
    let x = 5;
    makes_copy(x);
    println!("x is still valid: {}", x);
    
    let s1 = gives_ownership();
    println!("s1: {}", s1);
    
    let s2 = String::from("hello");
    let s3 = takes_and_gives_back(s2);
    println!("s3: {}", s3);
    
    let s1 = String::from("hello");
    let len = calculate_length(&s1);
    println!("Length of '{}' is {}", s1, len);
    
    let mut s = String::from("hello");
    change(&mut s);
    println!("Changed string: {}", s);
}

fn takes_ownership(s: String) {
    println!("Took ownership of: {}", s);
}

fn makes_copy(x: i32) {
    println!("Copied value: {}", x);
}

fn gives_ownership() -> String {
    String::from("returned")
}

fn takes_and_gives_back(s: String) -> String {
    s
}

fn calculate_length(s: &String) -> usize {
    s.len()
}

fn change(s: &mut String) {
    s.push_str(" world");
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_ownership_move() {
        let s1 = String::from("hello");
        let s2 = s1;
        assert_eq!(s2, "hello");
    }
    
    #[test]
    fn test_clone() {
        let s1 = String::from("hello");
        let s2 = s1.clone();
        assert_eq!(s1, "hello");
        assert_eq!(s2, "hello");
    }
    
    #[test]
    fn test_copy() {
        let x = 5;
        let y = x;
        assert_eq!(x, 5);
        assert_eq!(y, 5);
    }
}