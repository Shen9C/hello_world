pub mod error_handling;
pub mod unsafe_rust;

fn main() {
    println!("=== Day 4 Afternoon Exercises ===");
    
    error_handling::run();
    unsafe_rust::run();
    
    println!("=== Day 4 Afternoon Completed ===");
}