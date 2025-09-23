
use std::pin::pin;
use std::pin::Pin;
use std::time::Duration;

fn main() {
    trpl::run(async {

        let (tx, mut rx) = trpl::channel();
        let tx1 = tx.clone();

        let tx1_fut = pin!(async move {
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
        });

        let rx_fut = pin!(async {
            while let Some(value) = rx.recv().await {
                println!("received '{value}'");
            }
        });

        let tx_fut = pin!(async move {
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
        }); 


/*      Box was to just wrap these Futures as a single type to put them
 *      in the vec! But Pin wiill do the same without the need for heap
 *      allocation. you need to be explicity with the pinned reference,
 *      hence the pin!() macro above for each type 
 *       let futures: Vec<Pin<Box<dyn Future<Output = ()>>>> = vec![Box::pin(tx1_fut), Box::pin(rx_fut), Box::pin(tx_fut)];
*/
        /* dyn (dynamic) allows specific implmeentations of trait methods
         * to be determined at runtime for trait objects
         */
        let futures: Vec<Pin<&mut dyn Future<Output = ()>>> =
            vec![tx1_fut, rx_fut, tx_fut];

        /* Tradeoff: Deal with dynamic number of futures with join_all
         * , or use join! macro if the futures have different types,
         * but the number of types must be fixed with join! [1]
         */
        trpl::join_all(futures).await;
    });
}


/* [1] - Code example of using join!
 *
 * let a = async { 1u32 };
 * let b = async { "Hello1" };
 * let c = async { true };
 *
 * let (a_result, b_result, c_result) = trpl::join!(a, b, c);
 * println!("{a_result}, {b_result}, {c_result}");
 */

