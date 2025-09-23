
use std::pin::pin;
use std::pin::Pin;
use std::time::Duration;
use trpl::StreamExt;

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


        let futures: Vec<Pin<&mut dyn Future<Output = ()>>> =
            vec![tx1_fut, rx_fut, tx_fut];

      //trpl::join_all(futures).await;
      /* Instead of using join_all(), let's try to process the vec in-order
       * by awaiting each object
       */
       
        let iter = futures.iter();

        let mut stream = trpl::stream_from_iter(iter);

        while let Some(value) = stream.next().await {
             
        }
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

