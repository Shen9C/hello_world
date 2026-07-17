pub mod async_basics;
pub mod async_control_flow;
pub mod async_pitfalls;

fn main() {
    println!("=== Day 5 Afternoon Exercises: Async Concurrency ===\n");
    
    async_basics::run();
    async_control_flow::run();
    async_pitfalls::run();
    
    println!("=== Day 5 Afternoon Completed ===");
}
