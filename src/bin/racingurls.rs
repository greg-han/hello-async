
use trpl::{Either, Html};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    trpl::run(async {
        /* Futures in Rust are lazy!
         * these futures are created, but not acted upon yet.
         * await is what executes what is contained within them
         * what may be contained within us all....
         * each async represents a state machine that the runtime
         * can complete with await at the point of "running" 
         */
	let title_fut_1 = page_title(&args[1]);
	let title_fut_2 = page_title(&args[2]);

	let (url, maybe_title) = 
	    match trpl::race(title_fut_1, title_fut_2).await {
	        Either::Left(left) => left,
		Either::Right(right) => right,
	};
	
	println!("{url} returned first");
	match maybe_title {
	    Some(title) => println!("Its page title is: '{title}'"),
	    None => println!("Its title could not be parsed."),
	}
    })

}


async fn page_title(url: &str) -> (&str, Option<String>) {
    let text = trpl::get(url).await.text().await;
    let title = Html::parse(&text)
	.select_first("title")
	.map(|title| title.inner_html());
    (url, title)
}
