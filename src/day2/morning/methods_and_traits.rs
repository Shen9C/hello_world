pub fn run() {
    println!("\n--- Methods and Traits Exercises ---");
    
    struct Circle {
        radius: f64,
    }
    
    impl Circle {
        fn new(radius: f64) -> Self {
            Circle { radius }
        }
        
        fn area(&self) -> f64 {
            std::f64::consts::PI * self.radius * self.radius
        }
        
        fn diameter(&self) -> f64 {
            self.radius * 2.0
        }
        
        fn grow(&mut self, factor: f64) {
            self.radius *= factor;
        }
    }
    
    let mut c = Circle::new(5.0);
    println!("Circle area: {}", c.area());
    println!("Circle diameter: {}", c.diameter());
    c.grow(2.0);
    println!("After growing: radius = {}, area = {}", c.radius, c.area());
    
    trait Shape {
        fn area(&self) -> f64;
        fn perimeter(&self) -> f64;
        
        fn describe(&self) {
            println!("This shape has area {} and perimeter {}", self.area(), self.perimeter());
        }
    }
    
    struct Rectangle {
        width: f64,
        height: f64,
    }
    
    impl Shape for Rectangle {
        fn area(&self) -> f64 {
            self.width * self.height
        }
        
        fn perimeter(&self) -> f64 {
            2.0 * (self.width + self.height)
        }
    }
    
    struct Square {
        side: f64,
    }
    
    impl Shape for Square {
        fn area(&self) -> f64 {
            self.side * self.side
        }
        
        fn perimeter(&self) -> f64 {
            4.0 * self.side
        }
    }
    
    let rect = Rectangle { width: 3.0, height: 4.0 };
    let square = Square { side: 5.0 };
    
    rect.describe();
    square.describe();
    
    fn print_shape_info(s: &impl Shape) {
        println!("Area: {}, Perimeter: {}", s.area(), s.perimeter());
    }
    
    print_shape_info(&rect);
    print_shape_info(&square);
}

#[cfg(test)]
mod tests {
    use super::*;
    
    struct Circle {
        radius: f64,
    }
    
    impl Circle {
        fn area(&self) -> f64 {
            std::f64::consts::PI * self.radius * self.radius
        }
    }
    
    trait Shape {
        fn area(&self) -> f64;
    }
    
    impl Shape for Circle {
        fn area(&self) -> f64 {
            self.area()
        }
    }
    
    #[test]
    fn test_methods() {
        let c = Circle { radius: 2.0 };
        assert!((c.area() - 12.566).abs() < 0.001);
    }
    
    #[test]
    fn test_traits() {
        let c = Circle { radius: 3.0 };
        assert!((c.area() - 28.274).abs() < 0.001);
    }
}