
use std::time::Duration;

fn main() {
    /* Note that trpl::run's async block ensures that everything
     * within it is non-blocking! but everything outside the block
     * of the run function will block on run returning!
     * that's the point of the run block. options of where to 
     * transition between sync and async.
     */
    trpl::run(async {
        let (tx, mut rx) = trpl::channel();

        let val = String::from("hi");
        /* send() doesn't need to be awaited, it doesn't block
         * the channel it is being send to is unbounded.
         */
        tx.send(val).unwrap();

        /* recv() produces a Future in the global 
         * async runtime table to be polled
         * that needs to be await-ed
         * trpl::run(async does the same.
         * each async creates a task (Future) that
         * needs to be completed.
         * The distinction between Receiver::recv 
         * in std::mpsc::channel and trpl::Receiver::recv
         * is that the mpsc version is blocking and synchronous,
         * while the trpl version is async (non-blocking)
         * it creates a task (Future) and hands control back
         * to the runtime until message, or send side closes
         */
        let received = rx.recv().await.unwrap();
        println!("Got: {received}");

       

        /* The order in which the await keywords appear is the order in which
         * they are executed when the program runs.
         * (no sleep delay happens between messages.
         * unless you put tx and rx in their own async blocks!
         * then the runtime executes them separately as they have
         * their own Futures that are polled.
         * Note that we have nested Futures now. The outer Future is polled
         * and then the inner Futures are polled from the outer Futures
         * but they can all yield and are non blocking and poll will
         * "move on" recursively up if any outer or inner futures pending
         */
        //This is where the scope of tx is brought into tx_fut async!
        //let tx_fut = async {
        let tx_fut = async move {
            let vals = vec![
                String::from("hi"),
                String::from("from"),
                String::from("the"),
                String::from("future"),
            ];

            for val in vals {
                tx.send(val).unwrap();
                /* trpl::sleep creates a Future!
                 * but it's still non-blocking
                 * the actual sleep doesn't execute until
                 * it's await-ed
                 */
                trpl::sleep(Duration::from_millis(500)).await;
            }
        };

        /* These outer async blocks are now polled themselves
         * but you still need to join! otherwise they could be
         * sequential again
         */
        let rx_fut = async {
           /* Does this await every message in all cases?
            * note that the recv() Future ends when send() channel closes
            * yes, because the runtime pauses on every await until
            * another message arrives or channel closes
            */
            while let Some(value) = rx.recv().await {
                println!("received '{value}'");
            }
        };

        /* now we have "activated" (Futures are lazy)
         * the inner futures 
         * but this blocks the outer loop (trpl::run) !
         * you need to close the channel in order for 
         * this to work or drop the original tx.
         * but it's in the scope of the async of trpl::run 
         * if you close recv(), you might not get all msgs
         * To fix this, move the tx into the first async block
         * so that it drops as soon as that block goes out of scope
         * trpl::join completes with BOTH of the futures in it's params
         * have completed
         * Note: tx_fut Future completes as soon as all mssages send 
         * but the scope of tx remains in trpl::run
         */
        trpl::join(tx_fut, rx_fut).await;
    });


}


