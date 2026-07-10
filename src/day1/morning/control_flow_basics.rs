pub fn run() {
    println!("\n--- Control Flow Basics Exercises ---");
    
    let num = 42;
    
    if num > 50 {
        println!("{} is greater than 50", num);
    } else if num == 42 {
        println!("{} is the answer!", num);
    } else {
        println!("{} is less than 50", num);
    }
    
    let result = if num % 2 == 0 { "even" } else { "odd" };
    println!("{} is {}", num, result);
    
    for i in 1..=5 {
        println!("Count: {}", i);
    }
    
    let mut counter = 0;
    while counter < 5 {
        println!("While count: {}", counter);
        counter += 1;
    }
    
    let mut n = 3;
    loop {
        println!("Loop iteration: {}", n);
        n -= 1;
        if n == 0 {
            break;
        }
    }
    
    let fruits = ["apple", "banana", "cherry"];
    for (index, fruit) in fruits.iter().enumerate() {
        println!("Fruit {}: {}", index + 1, fruit);
    }
    
    println!("Factorial of 5: {}", factorial(5));
    println!("Factorial of 10: {}", factorial(10));
}

fn factorial(n: u32) -> u32 {
    if n == 0 {
        1
    } else {
        n * factorial(n - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_control_flow() {
        run();
    }
    
    #[test]
    fn test_factorial() {
        assert_eq!(factorial(0), 1);
        assert_eq!(factorial(1), 1);
        assert_eq!(factorial(5), 120);
        assert_eq!(factorial(10), 3628800);
    }
}