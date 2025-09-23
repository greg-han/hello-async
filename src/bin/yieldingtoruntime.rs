use std::time::Duration;
use std::thread;

fn main () {
    /* Experimenting with various constructs to return control back to runtime
     * with a focus on interleaving, and blocking vs non-blocking expressions
     * (threads vs async)
     */
    trpl::run(async {
        let a = async {
            println!("'a' started.");
            slow("a", 30);
            trpl::yield_now().await;
            //trpl::sleep(one_ms).await;
            slow("a", 10);
            trpl::yield_now().await;
            //trpl::sleep(one_ms).await;
            slow("a", 20);
            trpl::yield_now().await;
            //trpl::sleep(one_ms).await;
            //trpl::sleep(Duration::from_millis(50)).await;
            println!("'a' finished.");
        };

        let b = async {
            println!("'b' started.");
            slow("b", 75);
            trpl::yield_now().await;
            //trpl::sleep(one_ms).await;
            slow("b", 10);
            trpl::yield_now().await;
            //trpl::sleep(one_ms).await;
            slow("b", 15);
            trpl::yield_now().await;
            //trpl::sleep(one_ms).await;
            slow("b", 350);
            trpl::yield_now().await;
            //trpl::sleep(one_ms).await;
            //trpl::sleep(Duration::from_millis(50)).await;
            println!("'b' finished.");
        };

        /* If you removed one await from either async above, race would run
         * an async block until it ended, and the one with await would never run
         * await is what returns control, and trpl::race is what runs them.
         * if there is no await in either block, and no race, then nothing runs!
         * Futures in rust are lazy
         */
        trpl::race(a, b).await;
    });
}

fn slow(name: &str, ms: u64) {
    /* Note that this is std::sleep, not trpl sleep
     * trpl sleep is non blocking, while thread::sleep is
     * blocking for the current (calling) thread.
     */

    thread::sleep(Duration::from_millis(ms));
    println!("'{name}' ran for {ms}ms");
}


