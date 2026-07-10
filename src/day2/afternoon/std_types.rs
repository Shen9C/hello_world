pub fn run() {
    println!("\n--- Standard Library Types Exercises ---");
    
    let s1 = String::from("hello");
    let mut s2 = String::from("world");
    s2.push_str("!");
    println!("s1: {}, s2: {}", s1, s2);
    
    let s3 = s1 + &s2;
    println!("s3: {}", s3);
    
    let numbers = vec![1, 2, 3, 4, 5];
    println!("Numbers: {:?}", numbers);
    println!("First: {}, Last: {}", numbers[0], numbers[numbers.len() - 1]);
    
    let mut v = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    println!("Vector: {:?}", v);
    
    let hashmap = std::collections::HashMap::from([
        ("Alice", 30),
        ("Bob", 25),
        ("Charlie", 35),
    ]);
    println!("Alice's age: {}", hashmap.get("Alice").unwrap());
    
    let mut scores = std::collections::HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);
    println!("Scores: {:?}", scores);
    
    let result: Option<&i32> = scores.get("Blue");
    match result {
        Some(value) => println!("Blue score: {}", value),
        None => println!("Blue not found"),
    }
    
    let a = [1, 2, 3];
    let b = &a[1..];
    println!("Slice: {:?}", b);
    
    let text = "hello world";
    let word = &text[0..5];
    println!("Word: {}", word);
    
    let option: Option<i32> = Some(42);
    println!("Option: {:?}", option);
    println!("Unwrap: {}", option.unwrap_or(0));
    
    let result: Result<i32, &str> = Ok(100);
    match result {
        Ok(v) => println!("Result: {}", v),
        Err(e) => println!("Error: {}", e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_string() {
        let s = String::from("test");
        assert_eq!(s.len(), 4);
    }
    
    #[test]
    fn test_vec() {
        let mut v = vec![1, 2, 3];
        v.push(4);
        assert_eq!(v.len(), 4);
        assert_eq!(v[3], 4);
    }
    
    #[test]
    fn test_hashmap() {
        let mut map = std::collections::HashMap::new();
        map.insert("a", 1);
        map.insert("b", 2);
        assert_eq!(map.get("a"), Some(&1));
        assert_eq!(map.get("c"), None);
    }
}