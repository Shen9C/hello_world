pub fn run() {
    println!("\n--- Standard Library Traits Exercises ---");
    
    let a = 5;
    let b = 10;
    println!("a + b = {}", a + b);
    println!("a == b: {}", a == b);
    println!("a < b: {}", a < b);
    
    let s = String::from("hello");
    println!("String length: {}", s.len());
    
    struct Point {
        x: i32,
        y: i32,
    }
    
    impl std::fmt::Display for Point {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "({}, {})", self.x, self.y)
        }
    }
    
    let p = Point { x: 3, y: 4 };
    println!("Point: {}", p);
    
    impl std::fmt::Debug for Point {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("Point")
                .field("x", &self.x)
                .field("y", &self.y)
                .finish()
        }
    }
    
    println!("Point debug: {:?}", p);
    
    impl std::ops::Add for Point {
        type Output = Point;
        
        fn add(self, other: Point) -> Point {
            Point {
                x: self.x + other.x,
                y: self.y + other.y,
            }
        }
    }
    
    let p1 = Point { x: 1, y: 2 };
    let p2 = Point { x: 3, y: 4 };
    let p3 = p1 + p2;
    println!("p1 + p2 = {}", p3);
    
    impl std::clone::Clone for Point {
        fn clone(&self) -> Self {
            Point { x: self.x, y: self.y }
        }
    }
    
    let original = Point { x: 5, y: 6 };
    let cloned = original.clone();
    println!("Original: {}, Cloned: {}", original, cloned);
    
    let numbers = vec![1, 2, 3, 4, 5];
    let doubled: Vec<i32> = numbers.iter().map(|x| x * 2).collect();
    println!("Doubled: {:?}", doubled);
    
    let evens: Vec<i32> = numbers.into_iter().filter(|x| x % 2 == 0).collect();
    println!("Evens: {:?}", evens);
}

#[cfg(test)]
mod tests {
    use super::*;
    
    struct Point {
        x: i32,
        y: i32,
    }
    
    impl std::ops::Add for Point {
        type Output = Point;
        
        fn add(self, other: Point) -> Point {
            Point {
                x: self.x + other.x,
                y: self.y + other.y,
            }
        }
    }
    
    impl std::clone::Clone for Point {
        fn clone(&self) -> Self {
            Point { x: self.x, y: self.y }
        }
    }
    
    #[test]
    fn test_add_trait() {
        let p1 = Point { x: 1, y: 2 };
        let p2 = Point { x: 3, y: 4 };
        let p3 = p1 + p2;
        assert_eq!(p3.x, 4);
        assert_eq!(p3.y, 6);
    }
    
    #[test]
    fn test_clone_trait() {
        let original = Point { x: 5, y: 6 };
        let cloned = original.clone();
        assert_eq!(original.x, cloned.x);
        assert_eq!(original.y, cloned.y);
    }
    
    #[test]
    fn test_iterator_traits() {
        let numbers = vec![1, 2, 3, 4, 5];
        let sum: i32 = numbers.iter().sum();
        assert_eq!(sum, 15);
    }
}