//! Générateur reproductible à flux nommés.
//!
//! Chaque flux est dérivé de la graine racine du monde et d'un chemin lisible
//! (par exemple `"match/2043-03-14/imperial-origin"`). Deux flux de chemins différents
//! sont indépendants : ajouter un système plus tard ne déplace pas les tirages des autres.
//!
//! Algorithmes figés, écrits ici sans dépendance externe, pour qu'aucune mise à jour
//! de bibliothèque ne change les résultats : FNV-1a 64 bits pour hacher le chemin,
//! SplitMix64 pour initialiser l'état, xoshiro256** pour les tirages.
//! Changer l'un d'eux exige une nouvelle version du moteur.

pub const RNG_ALGORITHM: &str = "fnv1a64+splitmix64+xoshiro256starstar/v1";

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Graine racine d'un monde.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WorldSeed(pub u64);

impl WorldSeed {
    /// Ouvre le flux nommé `path`. Même graine et même chemin donnent toujours la même suite.
    pub fn stream(self, path: &str) -> Stream {
        let mut sm = self.0 ^ fnv1a64(path.as_bytes());
        let s = [
            splitmix64(&mut sm),
            splitmix64(&mut sm),
            splitmix64(&mut sm),
            splitmix64(&mut sm),
        ];
        Stream { s }
    }
}

/// Un flux xoshiro256**. Ne se partage pas entre systèmes : chacun ouvre le sien.
#[derive(Debug, Clone)]
pub struct Stream {
    s: [u64; 4],
}

impl Stream {
    pub fn next_u64(&mut self) -> u64 {
        let result = self.s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = self.s[1] << 17;
        self.s[2] ^= self.s[0];
        self.s[3] ^= self.s[1];
        self.s[1] ^= self.s[2];
        self.s[0] ^= self.s[3];
        self.s[2] ^= t;
        self.s[3] = self.s[3].rotate_left(45);
        result
    }

    /// Nombre dans [0, 1), 53 bits de précision, identique sur toutes les plateformes.
    pub fn next_unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }

    /// Entier uniforme dans [0, n), sans biais (méthode de Lemire avec rejet).
    pub fn below(&mut self, n: u64) -> u64 {
        assert!(n > 0, "below(0)");
        loop {
            let m = (self.next_u64() as u128) * (n as u128);
            let low = m as u64;
            if low >= n.wrapping_neg() % n {
                return (m >> 64) as u64;
            }
        }
    }

    /// Mélange de Fisher-Yates, déterministe.
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.below(i as u64 + 1) as usize;
            items.swap(i, j);
        }
    }
}

/// Empreinte d'une suite de tirages, pour comparer deux exécutions.
pub fn fingerprint(values: &[u64]) -> u64 {
    let mut bytes = Vec::with_capacity(values.len() * 8);
    for v in values {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    fnv1a64(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw(seed: u64, path: &str, n: usize) -> Vec<u64> {
        let mut s = WorldSeed(seed).stream(path);
        (0..n).map(|_| s.next_u64()).collect()
    }

    #[test]
    fn same_seed_same_path_same_sequence() {
        for path in ["match/a", "transfer/b", "generation/c"] {
            assert_eq!(draw(42, path, 1000), draw(42, path, 1000));
        }
    }

    #[test]
    fn streams_are_independent() {
        let a = draw(42, "match/a", 1000);
        let b = draw(42, "match/b", 1000);
        let c = draw(43, "match/a", 1000);
        assert_ne!(a, b);
        assert_ne!(a, c);
    }

    /// Valeurs figées : si ce test casse, l'algorithme a changé et les mondes existants
    /// ne seraient plus reproductibles. Ne jamais modifier les valeurs attendues pour le faire passer.
    #[test]
    fn frozen_reference_values() {
        let v = draw(2027, "reference/v1", 3);
        assert_eq!(v, FROZEN.to_vec(), "valeurs actuelles : {v:?}");
    }
    const FROZEN: [u64; 3] = [
        17566695936831064551,
        3846655373868054667,
        5836985451503363829,
    ];

    #[test]
    fn below_stays_in_range_and_is_roughly_uniform() {
        let mut s = WorldSeed(7).stream("uniform");
        let mut counts = [0u32; 10];
        for _ in 0..100_000 {
            counts[s.below(10) as usize] += 1;
        }
        for c in counts {
            assert!((9_500..10_500).contains(&c), "{counts:?}");
        }
    }

    #[test]
    fn unit_in_range() {
        let mut s = WorldSeed(1).stream("unit");
        for _ in 0..10_000 {
            let x = s.next_unit();
            assert!((0.0..1.0).contains(&x));
        }
    }

    #[test]
    fn shuffle_is_deterministic_and_a_permutation() {
        let mut a: Vec<u32> = (0..256).collect();
        let mut b = a.clone();
        WorldSeed(9).stream("groups/2027").shuffle(&mut a);
        WorldSeed(9).stream("groups/2027").shuffle(&mut b);
        assert_eq!(a, b);
        let mut sorted = a.clone();
        sorted.sort();
        assert_eq!(sorted, (0..256).collect::<Vec<_>>());
    }
}
