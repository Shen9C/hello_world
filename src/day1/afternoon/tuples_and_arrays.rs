pub fn run() {
    println!("\n--- Tuples and Arrays Exercises ---");
    
    let person = ("Alice", 30, 165.5);
    println!("Name: {}, Age: {}, Height: {}", person.0, person.1, person.2);
    
    let (name, age, height) = person;
    println!("Destructured: {} is {} years old, {} cm tall", name, age, height);
    
    let numbers = [1, 2, 3, 4, 5];
    println!("First element: {}", numbers[0]);
    println!("Array length: {}", numbers.len());
    
    let mut squares = [0; 5];
    for i in 0..5 {
        squares[i] = (i + 1) * (i + 1);
    }
    println!("Squares: {:?}", squares);
    
    let mixed = ("hello", 42, true);
    println!("Mixed tuple: {:?}", mixed);
    
    let coordinates: [(i32, i32); 3] = [(0, 0), (1, 1), (2, 4)];
    for (x, y) in coordinates {
        println!("Point ({}, {})", x, y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_tuples() {
        let t = (1, "hello");
        assert_eq!(t.0, 1);
        assert_eq!(t.1, "hello");
    }
    
    #[test]
    fn test_arrays() {
        let arr = [10, 20, 30];
        assert_eq!(arr.len(), 3);
        assert_eq!(arr[1], 20);
    }
}