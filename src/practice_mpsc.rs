use tokio::sync::mpsc;

pub async fn practice_mpsc() {
    let (tx, mut rx) = mpsc::channel(1);
    let tx1 = tx.clone(); // Clone sender for second producer

    // Producer 1: sends 1-4
    tokio::spawn(async move {
        for i in 1..5 {
            tx.send(i).await.unwrap();
        }
        println!("done sending");
    });

    // Producer 2: sends 5-9
    tokio::spawn(async move {
        for i in 5..10 {
            tx1.send(i).await.unwrap();
        }
        println!("done sending 2");
    });

    // Consumer: receives from both producers
    tokio::spawn(async move {
        while let Some(num) = rx.recv().await {
            println!("value of num {num}");
        }
    });
}