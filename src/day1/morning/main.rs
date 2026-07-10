pub mod hello_world;
pub mod types_and_values;
pub mod control_flow_basics;

fn main() {
    println!("=== Day 1 Morning Exercises ===");
    
    hello_world::run();
    types_and_values::run();
    control_flow_basics::run();
    
    println!("=== Day 1 Morning Completed ===");
}