pub mod iterators;
pub mod modules;
pub mod testing;

fn main() {
    println!("=== Day 4 Morning Exercises ===");
    
    iterators::run();
    modules::run();
    testing::run();
    
    println!("=== Day 4 Morning Completed ===");
}