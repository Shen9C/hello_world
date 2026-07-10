pub fn run() {
    println!("\n--- Types and Values Exercises ---");
    
    let x: i32 = 42;
    println!("x = {}", x);
    
    let y = 3.14;
    println!("y = {}, y type: {}", y, std::any::type_name::<f64>());
    
    let z = true;
    println!("z = {}", z);
    
    let c = '🦀';
    println!("c = {}", c);
    
    let s = "Hello, Rust!";
    println!("s = {}", s);
    
    let sum = x + 10;
    println!("x + 10 = {}", sum);
    
    let product = y * 2.0;
    println!("y * 2 = {}", product);
    
    let negation = !z;
    println!("!z = {}", negation);
    
    let comparison = x > 20;
    println!("x > 20 = {}", comparison);
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_types() {
        run();
    }
    
    #[test]
    fn test_arithmetic() {
        let a = 10;
        let b = 3;
        assert_eq!(a + b, 13);
        assert_eq!(a - b, 7);
        assert_eq!(a * b, 30);
        assert_eq!(a / b, 3);
        assert_eq!(a % b, 1);
    }
}