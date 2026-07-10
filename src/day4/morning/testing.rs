pub fn run() {
    println!("\n--- Testing Exercises ---");
    
    let result = add(2, 3);
    println!("add(2, 3) = {}", result);
    
    let result = greet("Alice");
    println!("greet(\"Alice\") = {}", result);
    
    let result = is_even(4);
    println!("is_even(4) = {}", result);
    
    let result = factorial(5);
    println!("factorial(5) = {}", result);
    
    let result = reverse_string("hello");
    println!("reverse_string(\"hello\") = {}", result);
    
    let result = sum_of_squares(vec![1, 2, 3, 4]);
    println!("sum_of_squares([1,2,3,4]) = {}", result);
}

pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

pub fn is_even(n: i32) -> bool {
    n % 2 == 0
}

pub fn factorial(n: u32) -> u32 {
    if n == 0 {
        1
    } else {
        n * factorial(n - 1)
    }
}

pub fn reverse_string(s: &str) -> String {
    s.chars().rev().collect()
}

pub fn sum_of_squares(v: Vec<i32>) -> i32 {
    v.iter().map(|x| x * x).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
        assert_eq!(add(-1, 1), 0);
        assert_eq!(add(0, 0), 0);
    }
    
    #[test]
    fn test_greet() {
        assert_eq!(greet("Alice"), "Hello, Alice!");
        assert_eq!(greet(""), "Hello, !");
    }
    
    #[test]
    fn test_is_even() {
        assert!(is_even(4));
        assert!(!is_even(5));
        assert!(is_even(0));
    }
    
    #[test]
    fn test_factorial() {
        assert_eq!(factorial(0), 1);
        assert_eq!(factorial(1), 1);
        assert_eq!(factorial(5), 120);
        assert_eq!(factorial(10), 3628800);
    }
    
    #[test]
    fn test_reverse_string() {
        assert_eq!(reverse_string("hello"), "olleh");
        assert_eq!(reverse_string(""), "");
        assert_eq!(reverse_string("a"), "a");
    }
    
    #[test]
    fn test_sum_of_squares() {
        assert_eq!(sum_of_squares(vec![1, 2, 3]), 14);
        assert_eq!(sum_of_squares(vec![]), 0);
        assert_eq!(sum_of_squares(vec![2, 4]), 20);
    }
    
    fn get_zero() -> i32 {
        0
    }

    #[test]
    #[should_panic]
    fn test_division_by_zero() {
        let _ = 1 / get_zero();
    }
}