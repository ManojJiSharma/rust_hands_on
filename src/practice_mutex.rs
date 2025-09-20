use std::sync::Arc;
use tokio::sync::Mutex;

pub async fn practice_mutex() {
    let counter = Arc::new(Mutex::new(0));

    // let mut handle = vec![];

    // for _ in 0..10 {
    // let counter = Arc::clone(counter);
    let counter1 = Arc::clone(&counter);
    let handler = tokio::spawn(async move {
        let mut num = counter1.lock().await;
        *num += 1;
        println!("From inside value {:?}", num);
    });

    let counter2 = Arc::clone(&counter);
    let handler2 = tokio::spawn(async move {
        let mut num = counter2.lock().await;
        *num += 1;
        println!("From inside value {:?}", num);
    });

    let _ = tokio::join!(handler,handler2);

    println!("value of counter : {:?}", counter);
    // }
}
