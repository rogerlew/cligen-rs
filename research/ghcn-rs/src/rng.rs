//! Reproduce the frozen development fixture's NumPy SeedSequence, PCG64
//! XSL-RR and bounded 32-bit integer stream. No generator RNG is involved.
use sha2::{Digest, Sha256};

pub fn seed(tag: &str, id: &str) -> u64 {
    let hash = Sha256::new().chain_update(tag).chain_update(id).finalize();
    u64::from_be_bytes(hash[..8].try_into().unwrap())
}

fn mix_word(word: u32, h: &mut u32, multiplier: u32) -> u32 {
    let mixed = word ^ *h;
    *h = h.wrapping_mul(multiplier);
    let x = mixed.wrapping_mul(*h);
    x ^ (x >> 16)
}

fn expand(seed: u64) -> [u64; 4] {
    let mut h = 0x43b0d7e5;
    let mut p = [seed as u32, (seed >> 32) as u32, 0, 0].map(|v| mix_word(v, &mut h, 0x931e8875));
    for i in 0..4 {
        for j in 0..4 {
            if i != j {
                let a = 0xca01f9ddu32.wrapping_mul(p[j]);
                let b = 0x4973f715u32.wrapping_mul(mix_word(p[i], &mut h, 0x931e8875));
                let x = a.wrapping_sub(b);
                p[j] = x ^ (x >> 16);
            }
        }
    }
    h = 0x8b51f9dd;
    std::array::from_fn(|i| {
        let lo = mix_word(p[i * 2 % 4], &mut h, 0x58f38ded);
        let hi = mix_word(p[(i * 2 + 1) % 4], &mut h, 0x58f38ded);
        (u64::from(hi) << 32) | u64::from(lo)
    })
}

pub struct Pcg {
    state: u128,
    step: u128,
    upper: Option<u32>,
}
impl Pcg {
    pub fn new(id: &str) -> Self {
        let [a, b, c, d] = expand(seed("ghcnh-outage-v1:", id));
        let combine = |x, y| (u128::from(x) << 64) | u128::from(y);
        let step = (combine(c, d) << 1) | 1;
        let mut rng = Self {
            state: step.wrapping_add(combine(a, b)),
            step,
            upper: None,
        };
        rng.advance();
        rng
    }
    fn advance(&mut self) {
        self.state = self
            .state
            .wrapping_mul(0x2360ed051fc65da44385df649fccf645)
            .wrapping_add(self.step);
    }
    fn word(&mut self) -> u32 {
        if let Some(high) = self.upper.take() {
            return high;
        }
        self.advance();
        let x = ((self.state >> 64) as u64 ^ self.state as u64)
            .rotate_right((self.state >> 122) as u32);
        self.upper = Some((x >> 32) as u32);
        x as u32
    }
    pub fn index(&mut self, limit: usize) -> usize {
        let n = limit as u32;
        let threshold = n.wrapping_neg() % n;
        loop {
            let x = u64::from(self.word()) * u64::from(n);
            if x as u32 >= threshold {
                return (x >> 32) as usize;
            }
        }
    }
}

#[test]
fn spokane_stream() {
    let mut rng = Pcg::new("USW00004136");
    let first: Vec<_> = (0..400)
        .map(|_| rng.index(161469 - 720 + 1))
        .step_by(100)
        .collect();
    assert_eq!(first, [11844, 95285, 140814, 117425]);
}
