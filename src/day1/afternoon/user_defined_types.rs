pub fn run() {
    println!("\n--- User Defined Types Exercises ---");
    
    struct Point {
        x: i32,
        y: i32,
    }
    
    let p = Point { x: 10, y: 20 };
    println!("Point: ({}, {})", p.x, p.y);
    
    struct Rectangle {
        width: u32,
        height: u32,
    }
    
    impl Rectangle {
        fn area(&self) -> u32 {
            self.width * self.height
        }
        
        fn perimeter(&self) -> u32 {
            2 * (self.width + self.height)
        }
    }
    
    let rect = Rectangle { width: 30, height: 50 };
    println!("Rectangle area: {}", rect.area());
    println!("Rectangle perimeter: {}", rect.perimeter());
    
    enum Color {
        Red,
        Green,
        Blue,
        Custom(u8, u8, u8),
    }
    
    let c = Color::Custom(128, 0, 128);
    match c {
        Color::Red => println!("Red"),
        Color::Green => println!("Green"),
        Color::Blue => println!("Blue"),
        Color::Custom(r, g, b) => println!("Custom: RGB({}, {}, {})", r, g, b),
    }
    
    enum Shape {
        Circle(f64),
        Square(f64),
        Rectangle(f64, f64),
    }
    
    let shape = Shape::Circle(5.0);
    match shape {
        Shape::Circle(r) => println!("Circle area: {}", std::f64::consts::PI * r * r),
        Shape::Square(s) => println!("Square area: {}", s * s),
        Shape::Rectangle(w, h) => println!("Rectangle area: {}", w * h),
    }
    
    struct Person {
        name: String,
        age: u32,
    }
    
    impl Person {
        fn new(name: &str, age: u32) -> Self {
            Person {
                name: name.to_string(),
                age,
            }
        }
        
        fn greet(&self) {
            println!("Hello, my name is {} and I'm {} years old", self.name, self.age);
        }
    }
    
    let alice = Person::new("Alice", 30);
    alice.greet();
}

#[cfg(test)]
mod tests {
    use super::*;
    
    struct Rectangle {
        width: u32,
        height: u32,
    }
    
    impl Rectangle {
        fn area(&self) -> u32 {
            self.width * self.height
        }
    }
    
    #[test]
    fn test_struct() {
        let rect = Rectangle { width: 10, height: 20 };
        assert_eq!(rect.area(), 200);
    }
    
    #[test]
    fn test_enum() {
        enum Option<T> {
            Some(T),
            None,
        }
        
        let x: Option<i32> = Option::Some(42);
        match x {
            Option::Some(v) => assert_eq!(v, 42),
            Option::None => panic!("Unexpected None"),
        }
    }
}