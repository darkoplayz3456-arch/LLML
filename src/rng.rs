// rng.rs — deterministic xorshift64 random number generator (zero dependencies)
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        let mut r = Rng { state: seed ^ 0xA0761D6478BD642F };
        if r.state == 0 {
            r.state = 0x9E3779B97F4A7C15;
        }
        r.next_u64();
        r
    }

    pub fn from_time() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(987654321);
        Rng::new(nanos)
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    /// uniform float in [0, 1)
    pub fn next_f64(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64) / ((1u64 << 53) as f64)
    }

    /// uniform float in [lo, hi)
    pub fn range_f64(&mut self, lo: f64, hi: f64) -> f64 {
        lo + self.next_f64() * (hi - lo)
    }

    /// uniform integer in [lo, hi] inclusive
    pub fn range_i64(&mut self, lo: i64, hi: i64) -> i64 {
        let span = (hi - lo + 1).max(1);
        lo + (self.next_f64() * span as f64).floor() as i64
    }

    /// standard normal via Box–Muller
    pub fn gaussian(&mut self, mean: f64, sd: f64) -> f64 {
        let mut u1 = self.next_f64();
        while u1 <= 0.0 {
            u1 = self.next_f64();
        }
        let u2 = self.next_f64();
        let z0 = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
        mean + sd * z0
    }

    pub fn shared() -> Rc<RefCell<Rng>> {
        Rc::new(RefCell::new(Rng::from_time()))
    }
}

/// Fisher–Yates shuffle of index pairs, shared by random.shuffle / sample / data.shuffle.
pub fn shuffle_slice<T>(items: &mut [T], rng: &mut Rng) {
    for i in (1..items.len()).rev() {
        let j = (rng.next_f64() * (i as f64 + 1.0)).floor() as usize % (i + 1);
        items.swap(i, j);
    }
}
