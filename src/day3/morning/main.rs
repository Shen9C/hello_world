pub mod memory_management;
pub mod smart_pointers;

fn main() {
    println!("=== Day 3 Morning Exercises ===");
    
    memory_management::run();
    smart_pointers::run();
    
    println!("=== Day 3 Morning Completed ===");
}