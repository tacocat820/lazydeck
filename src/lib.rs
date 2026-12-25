use std::collections::HashMap;

use rand::RngExt;

/// An iterator that returns random unique values in the range of 0..=n until there are none left
/// 
/// It can handle small samples from big ranges with little memory and time overhead as shown in the third example
/// 
/// # Examples
/// The following example will output randomly shuffled values from 0 to 100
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
/// let rng = StdRng::seed_from_u64(999);
/// let mut ld = LazyDeck::new(rng, 100);
/// 
/// assert!(ld.next() == Some(57))
/// ```
/// 
/// The following example will output 100 random unique unsigned integers between zero and one trillion 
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
    swaps : HashMap<usize, usize>,
    i : usize,
}
impl<T: RngExt> LazyDeck<T> {
    pub fn new(rng : T, n : usize) -> LazyDeck<T> {
        LazyDeck { 
            rng, 
            swaps : HashMap::new(),
            i : n,
        }
    }
}

impl<T: RngExt> Iterator for LazyDeck<T> {
    type Item = usize;
 
    /// Returns None if all of the elements have already been consumed
    fn next(&mut self) -> Option<usize> {

        if self.i == 0 { return None; }

        let j = self.rng.random_range(0..self.i);        
        
        let a_i = self.swaps.get(&self.i).unwrap_or(&self.i);
        let a_j = self.swaps.insert(j, *a_i).unwrap_or(j);

        self.i -= 1;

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

        assert!(items.len() == 100);

        let mut seen = HashSet::new();
        assert!(items.iter().any(|item| !seen.insert(item)) == false)
    }

    #[test]
    pub fn seeded_test() {
        let rng = StdRng::seed_from_u64(999);
        let mut deck = LazyDeck::new(rng, 100);

        assert!(deck.next() == Some(57))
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

        for _ in 0..100 {
            assert!(deck.next().is_some());
        }

        assert!(deck.next().is_none())
    }

    #[test]
    pub fn zero_test() {
        let rng = rand::rng();
        let mut deck = LazyDeck::new(rng, 0);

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
}