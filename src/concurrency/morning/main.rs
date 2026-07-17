pub mod threads;
pub mod channels;
pub mod send_sync;
pub mod shared_state;

fn main() {
    println!("=== Day 5 Morning Exercises: Concurrency ===\n");
    
    threads::run();
    channels::run();
    send_sync::run();
    shared_state::run();
    
    println!("=== Day 5 Morning Completed ===");
}
