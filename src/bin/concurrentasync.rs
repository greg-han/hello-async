
use std::time::Duration;

/* Interesting note about threads with async.
 * a thread can "work steal" a Future from the global task (Future)
 * table that is being polled by the runtime.
 * Some threads can steal Tasks from this
 * table and poll the tasks themselves, other threads are "recruited"
 * from the runtime during it's poll of the task (future) table
 * async does not need to be multi-threaded, so there is a distinction
 * between the two types of concurrency.
 */

fn main() {
    trpl::run(async {
       /* task(spawn_task) is put into a handle variable 
        * so that it can be join()ed later
        * remember that join() blocks the thread/runtime it's called from
        * until it completes. await does the same! because the task (handle)
        * itself is a Future.
        */
        //trpl::spawn_task(async {
        let handle = trpl::spawn_task(async {       
            for i in 1..10 {
                println!("hi number {i} from the first task!");
                trpl::sleep(Duration::from_millis(500)).await;
            }
        });

        for i in 1..5 {
            println!("hi number {i} from the second task!");
            trpl::sleep(Duration::from_millis(500)).await;
        }

    
       /* task (handle) is a Future! and it's Output type is 
        * Result<T> so we also unwrap() it.
        * unwrap() will panic! if None or Err
        * this is also where program stops to wait for spawn_task (handle)
        * analogous to join due to handle being a Future
        */
        handle.await.unwrap();
    });
}


