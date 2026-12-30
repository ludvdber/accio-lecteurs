//! Archives BIG, flux SCHl et index VP6 : ni panique ni boucle sans fin, et des places qui se tiennent.
#![no_main]

use lecteurs::{big, schl, vp6};
use libfuzzer_sys::fuzz_target;
use std::io::Cursor;

fuzz_target!(|donnees: &[u8]| {
    let n = donnees.len() as u64;
    let _ = big::entrees(&mut Cursor::new(donnees));
    let flux = schl::flux(Cursor::new(donnees), 0, n, false).unwrap();
    assert!(flux.iter().all(|&(debut, taille)| debut + taille <= n));
    assert!(flux.windows(2).all(|f| f[0].0 + f[0].1 <= f[1].0));
    let _ = schl::flux_a(Cursor::new(donnees), 0, n).unwrap();
    let _ = vp6::index(Cursor::new(donnees)).unwrap();
});
