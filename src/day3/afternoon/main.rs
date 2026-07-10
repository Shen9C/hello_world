pub mod borrowing;
pub mod lifetimes;

fn main() {
    println!("=== Day 3 Afternoon Exercises ===");
    
    borrowing::run();
    lifetimes::run();
    
    println!("=== Day 3 Afternoon Completed ===");
}