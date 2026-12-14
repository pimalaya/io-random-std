#![cfg_attr(docsrs, feature(doc_cfg))]

//! # io-random-std
//!
//! The std host of the [io-random] request: [`RandomHost`], the random
//! module of an [io-free] application's catalogue, answering
//! [`RandomBytes`] from the operating system's secure source (getrandom).
//!
//! The crate root is the module an application names in its catalogue: it
//! exports [`Module`] and [`Slot`], so a line reads
//!
//! ```rust,ignore
//! use io_free::app;
//!
//! app! {
//!     random: io_random_std;
//! }
//! ```
//!
//! ## Bytes asked, bytes given
//!
//! The host draws exactly the number of bytes asked, none for a zero
//! count. A failing source is answered [`RandomError::Failed`], its error
//! whole as the source: no weaker source is tried.
//!
//! ## Other hosts
//!
//! The operating system's source answers at once and needs no runtime: the
//! host serves io-free's `ServeAsync` as well as `Serve`, so an
//! `app_async!` catalogue names it too, under any runtime.
//!
//! [io-free]: https://docs.rs/io-free
//! [io-random]: https://docs.rs/io-random

use getrandom::fill;
use io_free::{
    app::{self, Serve, ServeAsync},
    buffer::HostBuffers,
    pump::Answer,
    vocab::Yields,
};
use io_random::{RandomBytes, RandomError, RandomSlot};
use log::trace;

/// Draws the random bytes an application's coroutines ask for.
#[derive(Clone, Copy, Debug, Default)]
pub struct RandomHost;

impl RandomHost {
    /// Draws exactly `len` bytes.
    fn bytes(&self, len: usize) -> Result<Vec<u8>, RandomError> {
        trace!("draw {len} random bytes");

        let mut bytes = vec![0; len];
        fill(&mut bytes).map_err(RandomError::failed)?;

        Ok(bytes)
    }
}

/// Built from nothing.
impl app::Module<'_> for RandomHost {
    type Vocab = RandomBytes;
    type View = ();

    fn new((): ()) -> Self {
        Self
    }
}

/// Serves [`RandomBytes`], a failing source being [`RandomError::Failed`]:
/// no weaker source is tried.
impl<V: Yields<RandomBytes>> Serve<RandomBytes, V> for RandomHost {
    fn serve<B: HostBuffers>(&mut self, len: usize, answer: Answer<'_, V, B>) {
        answer.reply(V::reply(self.bytes(len)));
    }
}

/// Serves [`RandomBytes`] as [`Serve`] does: the operating system's source
/// answers at once, so any runtime takes it.
impl<V: Yields<RandomBytes>> ServeAsync<RandomBytes, V> for RandomHost {
    async fn serve<B: HostBuffers>(&mut self, len: usize, answer: Answer<'_, V, B>) {
        answer.reply(V::reply(self.bytes(len)));
    }
}

/// The module `app!` and `app_async!` read.
pub type Module<'a> = RandomHost;

/// Its slot.
pub type Slot = RandomSlot;
