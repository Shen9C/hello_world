pub mod pattern_matching;
pub mod methods_and_traits;
pub mod generics;

fn main() {
    println!("=== Day 2 Morning Exercises ===");
    
    pattern_matching::run();
    methods_and_traits::run();
    generics::run();
    
    println!("=== Day 2 Morning Completed ===");
}