//! Les parties de HP4 à HP8 : des octets quelconques donnent une erreur, jamais une panique.
#![no_main]

use lecteurs::parties::{entites_hp4, fiches_hp4, partie_hp6, partie_hp7, parties_hp5};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|donnees: &[u8]| {
    let _ = entites_hp4(donnees);
    let _ = fiches_hp4(donnees);
    let _ = partie_hp6(donnees);
    let _ = partie_hp7(donnees);
    for p in parties_hp5(donnees).unwrap_or_default() {
        assert!(p.drapeaux.is_none_or(|d| d.len() == 0xCC));
    }
});
