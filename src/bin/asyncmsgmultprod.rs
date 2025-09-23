
use std::time::Duration;

/* Multiple-Producer version of asyncmessagepassing.rs */
fn main() {
    trpl::run(async {
        let (tx, mut rx) = trpl::channel();

        /* Note that this is purposefully put outside of the scope
         * of tx1_fut, so that it can be moved into it
         */
        let tx1 = tx.clone();

        let tx1_fut = async move {
            let vals = vec![
                String::from("hi"), 
                String::from("from"), 
                String::from("the"), 
                String::from("future"), 
            ];

            for val in vals {
                tx1.send(val).unwrap();
                trpl::sleep(Duration::from_millis(500)).await;
            }
        };

        /* rx.recv() being in this while loop is what caused
         * a block on trpl::join() without moving tx into scope
         * of an ending block
         * because it's Future (recv()) 
         * will never complete, and thus the rx_fut will also
         * never complete
         *
         * Note that it's position in this code doesn't matter!
         * it could also be at the bottom. It creates a Future
         * on the runtime table that is polled asynchronously
         * the key is the order that the Futures are awaited
         * not in which they are created.
         */
        let rx_fut = async {
            while let Some(value) = rx.recv().await {
                println!("received '{value}'");
            }
        };

        /* Remember that move will move everything from out of scope
         * brought into it's scope (moves ownership)
         * here, we move the original tx from the (tx, mut rx) tuple
         * above into the scope of this async block
         * and it will be dropped as soon as this async Future
         * completes.
         */
        let tx_fut = async move {
            let vals = vec![
                String::from("more"),
                String::from("messages"),
                String::from("for"),
                String::from("you"),
            ];

            for val in vals {
                tx.send(val).unwrap();
                trpl::sleep(Duration::from_millis(1500)).await;
            }
        }; 
        /* Note that the completion of the tx_fut async
         * is implicit. There is nothing left to do
         * so it completes. even though Futures are lazy
         * there are no more await points inside.
         */

        trpl::join3(tx1_fut, tx_fut, rx_fut).await;

    });
}
