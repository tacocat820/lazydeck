use std::collections::HashMap;

use rand::{RngExt, rngs::StdRng};

pub struct LazyDeck {
    rng : StdRng,
    swaps : HashMap<usize, usize>,
    i : usize,
}
impl LazyDeck {
    pub fn new(rng : StdRng, n : usize) -> LazyDeck {
        LazyDeck { 
            rng, 
            swaps : HashMap::new(),
            i : n,
        }
    }
    pub fn next(&mut self) -> Option<usize> {
        if self.i == 0 { return None; }

        let j = self.rng.random_range(0..self.i);        
        
        let i = self.swaps.get(&self.i).unwrap_or(&self.i);
        let r = self.swaps.insert(j, *i).unwrap_or(j);

        self.i -= 1;

        return Some(r);
    }
}

#[cfg(test)] 
mod tests {
    use std::{collections::HashSet, println};
    use rand::{SeedableRng, rngs::StdRng};

    use super::*;

    #[test]
    pub fn uniqueness_test() {
        let rng = StdRng::seed_from_u64(999);
        let mut rs = LazyDeck::new(rng, 100);

        let mut items = Vec::with_capacity(100);

        for _ in 0..100 {
            items.push(rs.next().expect("cannot get next()"));
            println!("{}", items.last().unwrap());
        }

        let mut seen = HashSet::new();
        assert!(items.iter().any(|item| !seen.insert(item)) == false)
    }

    #[test]
    pub fn speed_test() {
        let len = 1_000_000;

        let rng = StdRng::seed_from_u64(999);
        let mut rs = LazyDeck::new(rng, len);


        for _ in 0..len {
            let _ = rs.next().expect("cannot get next()");
        }
    }

    #[test]
    pub fn fail_test() {
        let rng = StdRng::seed_from_u64(999);
        let mut rs = LazyDeck::new(rng, 100);

        for _ in 0..100 {
            assert!(rs.next().is_some());
        }

        assert!(rs.next().is_none())
    }

    #[test]
    pub fn zero_test() {
        let rng = StdRng::seed_from_u64(999);
        let mut rs = LazyDeck::new(rng, 0);

        assert!(rs.next().is_none())
    }
}