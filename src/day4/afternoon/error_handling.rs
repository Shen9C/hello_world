pub fn run() {
    println!("\n--- Error Handling Exercises ---");
    
    let result = divide(10.0, 2.0);
    match result {
        Ok(v) => println!("10 / 2 = {}", v),
        Err(e) => println!("Error: {}", e),
    }
    
    let result = divide(10.0, 0.0);
    match result {
        Ok(v) => println!("10 / 0 = {}", v),
        Err(e) => println!("Error dividing by zero: {}", e),
    }
    
    let num = parse_number("42");
    match num {
        Ok(n) => println!("Parsed number: {}", n),
        Err(e) => println!("Parse error: {}", e),
    }
    
    let num = parse_number("abc");
    match num {
        Ok(n) => println!("Parsed number: {}", n),
        Err(e) => println!("Parse error: {}", e),
    }
    
    let result = process_file("data.txt");
    match result {
        Ok(content) => println!("File content (first 50 chars): {:?}", content.chars().take(50).collect::<String>()),
        Err(e) => println!("File error: {}", e),
    }
    
    let result = calculate(100, 50);
    println!("Calculation result: {:?}", result);
    
    let v = vec![1, 2, 3];
    let element = v.get(0);
    println!("Element at index 0: {:?}", element);
    
    let element = v.get(10);
    println!("Element at index 10: {:?}", element);
}

fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("Cannot divide by zero"))
    } else {
        Ok(a / b)
    }
}

fn parse_number(s: &str) -> Result<i32, std::num::ParseIntError> {
    s.parse::<i32>()
}

fn process_file(path: &str) -> Result<String, std::io::Error> {
    std::fs::read_to_string(path)
}

fn calculate(a: i32, b: i32) -> Result<i32, &'static str> {
    if b == 0 {
        Err("Division by zero")
    } else if a < b {
        Err("First number must be greater than second")
    } else {
        Ok(a / b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_divide() {
        assert_eq!(divide(10.0, 2.0), Ok(5.0));
        assert!(divide(10.0, 0.0).is_err());
    }
    
    #[test]
    fn test_parse_number() {
        assert_eq!(parse_number("42"), Ok(42));
        assert!(parse_number("abc").is_err());
    }
    
    #[test]
    fn test_calculate() {
        assert_eq!(calculate(10, 2), Ok(5));
        assert!(calculate(10, 0).is_err());
        assert!(calculate(5, 10).is_err());
    }
    
    #[test]
    fn test_option() {
        let v = vec![1, 2, 3];
        assert_eq!(v.get(0), Some(&1));
        assert_eq!(v.get(10), None);
    }
}