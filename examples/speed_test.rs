use std::hint::black_box;

use lazydeck::LazyDeck;
use rand::{SeedableRng, rngs::StdRng};

const N: usize = 1_000_000;
const M: usize = 100;
const ITERS: u64 = 50_000;

fn main() {
    for seed in 0..ITERS {
        let rng = StdRng::seed_from_u64(seed);
        let deck = LazyDeck::new(rng, black_box(N));

        for i in deck.take(black_box(M)) {
            black_box(i);
        }
    }
}
