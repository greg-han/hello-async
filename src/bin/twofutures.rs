
use std::time::Duration;

fn main() {
    trpl::run(async {
        //These async scope blocks are expressions, but they do not return
        //values here
        let fut1 = async {
            for i in 1..10 {
                println!("hi number {i} from the first task!");
                trpl::sleep(Duration::from_millis(500)).await;
            }
        };

        let fut2 = async {
            for i in 1..5 {
                println!("hi number {i} from the second task!");
                trpl::sleep(Duration::from_millis(500)).await;
            }
        };

       /* This trpl::join is for both Futures (not all futures are threads in rust)
        * this is just also called join.
        * Note, we are no longer waiting for two Futures, a new Future combining
        * both fut1 and fut2 is created by trpl::join()! you then get a tuple
        * however, since fut1 and fut2's async blocks do not return anything
        * you get a tuple with unit values ((),())
        * Async rust decides which task to check (not the OS) and trpl::join()
        * is fair, meaning it will check each future equally.
        * The result is an "in-order" output fut1,fut2,fut1,fut2, etc... 
        */
        trpl::join(fut1, fut2).await;
    });
}
