pub fn run() {
    println!("\n--- Borrowing Exercises ---");
    
    let s1 = String::from("hello");
    let s2 = String::from("world");
    let result = longest(&s1, &s2);
    println!("Longest string: {}", result);
    
    let mut s = String::from("hello");
    let r1 = &s;
    let r2 = &s;
    println!("r1: {}, r2: {}", r1, r2);
    
    let mut s = String::from("hello");
    let r1 = &mut s;
    *r1 = String::from("world");
    println!("s after mutation: {}", s);
    
    let mut s = String::from("hello");
    {
        let r1 = &mut s;
        *r1 = String::from("world");
    }
    let r2 = &s;
    println!("r2: {}", r2);
    
    struct Point {
        x: i32,
        y: i32,
    }
    
    let mut p = Point { x: 0, y: 0 };
    let r = &mut p.x;
    *r += 10;
    println!("Point: ({}, {})", p.x, p.y);
    
    let v = vec![1, 2, 3, 4, 5];
    let slice = &v[1..4];
    println!("Slice: {:?}", slice);
    
    let s = String::from("hello world");
    let word = first_word(&s);
    println!("First word: {}", word);
    
    let text = String::from("hello world");
    let word = first_word_slice(&text);
    println!("First word slice: {}", word);
}

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn first_word(s: &String) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    &s[..]
}

fn first_word_slice(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    &s[..]
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_longest() {
        let a = "abcd";
        let b = "xyz";
        assert_eq!(longest(a, b), "abcd");
    }
    
    #[test]
    fn test_first_word() {
        let s = String::from("hello world");
        assert_eq!(first_word(&s), "hello");
    }
    
    #[test]
    fn test_slice() {
        let v = vec![1, 2, 3, 4, 5];
        let s = &v[1..4];
        assert_eq!(s, &[2, 3, 4]);
    }
}