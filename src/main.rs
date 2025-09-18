
use std::future::Future;
use trpl::{Either, Html};

/* When rust sees async block, it compiles into a type that impls the Future trait
 * when async is on a fn, compiles into non-async fn whos body is async block
 * async function is equivalent to a function that returns a Future of the
 * return type.
 */
/*
async fn page_title(url: &str) -> Option<String> {
    //await is a postfix keyword (comes after the expression)
    //could also be written as trpl::get(url).await.text().await;
    let response = trpl::get(url).await;
    let response_text = response.text().await;
    /* Notice that there is no ; here, that's because this is a return value
     * select_first() finds the first css selector with the param tagged element
     * Option::map with no match is idomatic, does nothing if nothing is present
     * what is finally returned from map is Option<String>
     */
    Html::parse(&response_text)
        .select_first("title")
        .map(|title_element| title_element.inner_html())
}
*/
//the above fn is equivalent to:

fn page_title(url: &str) -> impl Future<Output = Option<String>> {
    //blocks are expressions this whole block is expression returned from fn
    //async move vs async due to the url as a parameter
    async move {
        let text = trpl::get(url).await.text().await;
        Html::parse(&text)
            .select_first("title")
            .map(|title| title.inner_html())
    }
}


/* async fn main() {
 * main can't be async! async needs a runtime!
 * main initializes a runtime, but itself is not a runtime!
 * each await is a state machine with control handed back to runtime
 * at each point
 * trpl::run sets up a runtime to run the future passed in.
 * sets up a future as an arg and runs it to completion
 * once future is complete, run returns whatever future produced.
 */

fn main() {
    let args: Vec<String> = std::env::args().collect();

    trpl::run(async {
        let url = &args[1];
        match page_title(url).await {
            Some(title) => println!("The title for {url} was {title}"),
            None => println!("{url} had no title"),
        }
    })

}








