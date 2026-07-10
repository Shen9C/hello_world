pub mod tuples_and_arrays;
pub mod references;
pub mod user_defined_types;

fn main() {
    println!("=== Day 1 Afternoon Exercises ===");
    
    tuples_and_arrays::run();
    references::run();
    user_defined_types::run();
    
    println!("=== Day 1 Afternoon Completed ===");
}