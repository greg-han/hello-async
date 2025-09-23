
/* Sometimes you want all futures to finish, othertimes you 
 * may only need some future from a set to finish before
 * moving on (racing one vs another)
 */

use std::time::Duration;

fn main () {
    trpl::run(async {

        let slow = async {
            println!("'slow' started.");
            trpl::sleep(Duration::from_millis(100)).await;
            println!("'slow' finished.");
        };

        let fast = async {
            println!("'fast' started.");
            trpl::sleep(Duration::from_millis(50)).await;
            println!("'fast' finished.");
        };

        /* race is not "fair" always runs the Future passed in first.
         * Other impl's are fair and will choose which to poll first.
         * to test, switch slow and fast as args for trpl::race(,)
         *
         * At each await point, Rust gives a runtime a chance to pause
         * the task and switch to another one if the future being awaited
         * isn't ready.
         * The inverse is also true: Rust only pauses async blocks and hands
         * control back to a runtime at an await point. Everything between
         * await points is sychronous. Meaning a Future in async, without
         * an await, you can starve other Futures.
         */

        trpl::race(slow, fast).await;

    });
}
