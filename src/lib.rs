use rustc_hash::FxHashMap;

use rand::RngExt;

/// An iterator that returns random unique values in the range of 0..=n until there are none left
/// 
/// It can handle small samples from big ranges with little memory and time overhead as shown in the third example
/// 
/// # Examples
/// This example will output randomly shuffled values between 0 and 100:
/// 
/// ```rust
/// use lazydeck::LazyDeck;
/// 
/// let rng = rand::rng();
/// let mut deck = LazyDeck::new(rng, 100);
/// 
/// for i in deck {
///     print!("{} ", i);
/// }
/// println!();
/// ```
/// 
/// The struct can be used with any type of random number generator that implements rand::RngExt:
/// 
/// ```rust
/// use rand::rngs::StdRng;
/// use rand::SeedableRng;
/// use lazydeck::LazyDeck;
/// 
/// let rng_a = StdRng::seed_from_u64(999);
/// let mut ld_a = LazyDeck::new(rng_a, 100);
/// 
/// let rng_b = StdRng::seed_from_u64(999);
/// let mut ld_b = LazyDeck::new(rng_b, 100);
/// 
/// assert!(ld_a.next() == ld_b.next())
/// ```
/// 
/// The following example will output 100 random unique unsigned integers between zero and one trillion:
/// 
/// ```rust
/// use lazydeck::LazyDeck;
/// 
/// let rng = rand::rng();
/// let mut deck = LazyDeck::new(rng, 1_000_000_000_000);
/// 
/// for _ in 0..100 {
///     print!("{} ", deck.next().unwrap());
/// }
/// println!();
/// ```
/// 
/// # Space and time complexity
/// Space complexity: O(m), where m is the number of values generated
/// 
/// Time complexity: O(1) on average per call
/// 
pub struct LazyDeck<T: RngExt> {
    rng : T,
    swaps : FxHashMap<usize, usize>,
    i : usize,
}
impl<T: RngExt> LazyDeck<T> {
    pub fn new(rng : T, n : usize) -> LazyDeck<T> {
        LazyDeck { 
            rng, 
            swaps : FxHashMap::default(),
            i : n + 1,
        }
    }
}

impl<T: RngExt> Iterator for LazyDeck<T> {
    type Item = usize;
 
    /// Returns None if all of the elements have already been consumed
    fn next(&mut self) -> Option<usize> {

        if self.i == 0 { return None; }

        let j = self.rng.random_range(0..self.i);
        self.i -= 1;       
        
        let a_i = self.swaps.get(&self.i).unwrap_or(&self.i);
        let a_j = self.swaps.insert(j, *a_i).unwrap_or(j);

        Some(a_j)
    }
}

#[cfg(test)] 
mod tests {
    use std::collections::HashSet;
    use rand::{SeedableRng, rngs::StdRng};

    use super::*;

    #[test]
    pub fn uniqueness_test() {
        let rng = rand::rng();
        let deck = LazyDeck::new(rng, 100);

        let mut items = Vec::with_capacity(100);

        for i in deck {
            items.push(i);
        }

        assert!(items.len() == 101);

        let mut seen = HashSet::new();
        assert!(items.iter().any(|item| !seen.insert(item)) == false)
    }

    #[test]
    pub fn seeded_test() {
        let rng_a = StdRng::seed_from_u64(999);
        let mut deck_a = LazyDeck::new(rng_a, 100);
    
        let rng_b = StdRng::seed_from_u64(999);
        let mut deck_b = LazyDeck::new(rng_b, 100);
    
        assert_eq!(deck_a.next(), deck_b.next());
    }

    #[test]
    pub fn speed_test() {
        let len = 1_000_000;

        let rng = rand::rng();
        let mut deck = LazyDeck::new(rng, len);


        for _ in 0..len {
            let _ = deck.next().expect("cannot get next()");
        }
    }

    #[test]
    pub fn fail_test() {
        let rng = rand::rng();
        let mut deck = LazyDeck::new(rng, 100);

        for _ in 0..101 {
            assert!(deck.next().is_some());
        }

        assert!(deck.next().is_none())
    }

    #[test]
    pub fn zero_test() {
        let rng = rand::rng();
        let mut deck = LazyDeck::new(rng, 0);

        assert_eq!(deck.next(), Some(0));
        assert!(deck.next().is_none())
    }

    #[test]
    pub fn nine_nine_nine_test() {
        let rng = rand::rng();
        let mut deck = LazyDeck::new(rng, 1_000_000_000_000);
            
        for _ in 0..100 {
            print!("{} ", deck.next().unwrap());
        }
        println!();
    }

    #[test]
    pub fn full_range_test() {
        let rng = rand::rng();
        let deck = LazyDeck::new(rng, 10);
        let mut items = Vec::with_capacity(11);

        for i in deck {
            items.push(i);
        }

        items.sort();

        assert_eq!(items, vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
    }
}
