//! # Hello
//!
//! A coroutine drawing a nonce, run on an application whose random module
//! is io-random-std's. README.md shows this file as is.

use io_free::{app, io::Io, run::Run};
use io_random::{RandomAsk, RandomError, RandomIo};

/// The protocol: no source of its own, only requests.
async fn nonce<V: RandomIo>(io: Io<V>) -> Result<String, RandomError> {
    let bytes = io.random_bytes(12).await?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

app! {
    random: io_random_std;
}

fn main() {
    let mut app = App::new(&());
    println!("nonce {}", app.run(nonce).unwrap());
}
