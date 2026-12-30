//! Les textes d'EA : jamais de panique, et jamais plus de texte que seize fois le flux.
#![no_main]

use lecteurs::textes_ea::{rangs_loc, textes_loc, textes_tx};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|donnees: &[u8]| {
    assert!(textes_loc(donnees).iter().map(String::len).sum::<usize>() <= 16 * donnees.len());
    assert!(8 * rangs_loc(donnees).len() <= donnees.len());
    let _ = textes_tx(donnees);
});
