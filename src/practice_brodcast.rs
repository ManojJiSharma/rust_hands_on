use std::{thread::sleep, time::Duration};

use tokio::{join, sync::broadcast};



pub async  fn practice_brodcast() {
    //channel
    let (tx, _rx) = broadcast::channel(32);


    // Each new receiver subscribes
    let mut rx1 = tx.subscribe();
    let mut rx2 = tx.subscribe();

    //sender
    let sender = tokio::spawn(async move {
        for i in  1..5 {
            tx.send(i).unwrap();
        }
    });


    let reciver1 = tokio::spawn(async move {
        while let Ok(num) = rx1.recv().await {
            println!("from rx1 => {num}");
        }
    });

    let reciver2 = tokio::spawn(async move {
        while let Ok(num) = rx2.recv().await {

            sleep(Duration::from_secs(2));
            println!("from rx2 ====> {num}");
        }
    });

    let _ = join!(sender,reciver1, reciver2);


}