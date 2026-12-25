# Lazydeck
An iterator that returns random unique values in the range of 0..=n until there are none left

It can handle small samples from big ranges with little memory and time overhead as shown in the third example

# Examples
The following example will output randomly shuffled values from 0 to 100

```rust
use lazydeck::LazyDeck;

let rng = rand::rng();
let mut deck = LazyDeck::new(rng, 100);

for i in deck {
    print!("{} ", i);
}
println!();
```

The struct can be used with any type of random number generator that implements rand::RngExt:

```rust
use rand::rngs::StdRng;
use rand::SeedableRng;
use lazydeck::LazyDeck;

let rng = StdRng::seed_from_u64(999);
let mut ld = LazyDeck::new(rng, 100);

assert!(ld.next() == Some(57))
```

The following example will output 100 random unique unsigned integers between zero and one trillion 

```rust
use lazydeck::LazyDeck;

let rng = rand::rng();
let mut deck = LazyDeck::new(rng, 1_000_000_000_000);

for _ in 0..100 {
    print!("{} ", deck.next().unwrap());
}
println!();
```

# Space and time complexity
Space complexity: O(m), where m is the number of values generated

Time complexity: O(1) on average per call
