pub fn run() {
    println!("\n--- Modules Exercises ---");
    
    mod front_of_house {
        pub mod hosting {
            pub fn add_to_waitlist() {
                println!("Adding to waitlist");
            }
        }
    }
    
    front_of_house::hosting::add_to_waitlist();
    
    use front_of_house::hosting;
    hosting::add_to_waitlist();
    
    pub mod restaurant {
        pub mod kitchen {
            fn cook_order() {
                println!("Cooking order");
            }
            
            pub fn serve_order() {
                cook_order();
                println!("Serving order");
            }
        }
    }
    
    restaurant::kitchen::serve_order();
    
    mod math {
        pub fn add(a: i32, b: i32) -> i32 {
            a + b
        }
        
        pub fn subtract(a: i32, b: i32) -> i32 {
            a - b
        }
        
        pub mod advanced {
            pub fn multiply(a: i32, b: i32) -> i32 {
                a * b
            }
            
            pub fn divide(a: i32, b: i32) -> i32 {
                a / b
            }
        }
    }
    
    use math::advanced::multiply;
    println!("3 * 4 = {}", multiply(3, 4));
    println!("5 + 6 = {}", math::add(5, 6));
    println!("10 - 3 = {}", math::subtract(10, 3));
    
    mod config {
        pub struct Settings {
            pub debug: bool,
            pub port: u16,
        }
        
        impl Settings {
            pub fn new() -> Settings {
                Settings {
                    debug: true,
                    port: 8080,
                }
            }
        }
    }
    
    let settings = config::Settings::new();
    println!("Debug mode: {}, Port: {}", settings.debug, settings.port);
    
    mod utils {
        pub fn format_number(n: f64) -> String {
            format!("{:.2}", n)
        }
        
        pub fn capitalize(s: &str) -> String {
            let mut c = s.chars();
            match c.next() {
                None => String::new(),
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
            }
        }
    }
    
    println!("Formatted: {}", utils::format_number(3.14159));
    println!("Capitalized: {}", utils::capitalize("hello"));
}

#[cfg(test)]
mod tests {
    use super::*;
    
    mod math {
        pub fn add(a: i32, b: i32) -> i32 {
            a + b
        }
    }
    
    #[test]
    fn test_module_function() {
        assert_eq!(math::add(2, 3), 5);
    }
    
    #[test]
    fn test_use_statement() {
        assert_eq!(math::add(10, 20), 30);
    }
}