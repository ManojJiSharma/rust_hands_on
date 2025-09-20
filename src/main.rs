mod hash_map;
mod practice_brodcast;
mod practice_mpsc;
mod practice_mutex;

#[tokio::main]
async fn main() {
    println!("=================================================");
    // Multi-producer, single-consumer channels
    practice_mpsc::practice_mpsc().await;

    println!("=================================================");
    // Broadcast channels - one-to-many
    practice_brodcast::practice_brodcast().await;

    println!("====================Now mutex=============================");
    // Shared state with mutex
    practice_mutex::practice_mutex().await;

    println!("=================================================");
    // Basic HashMap operations
    hash_map::practice_hashmap();

    println!("========================ALL DONE=========================");
}