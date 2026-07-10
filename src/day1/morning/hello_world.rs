pub fn run() {
    println!("\n--- Hello World Exercises ---");
    
    println!("Hello 🌍!");
    
    println!("Hello, Rust!");
    
    println!("Hello from module: {}", module_path!());
    
    let name = "Rust Learner";
    println!("Hello, {}!", name);
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_hello_world() {
        run();
    }
}