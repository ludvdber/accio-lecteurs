//! Un flux STRM : tout élément rendu tient dans le flux.
#![no_main]

use lecteurs::strm::elements;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|donnees: &[u8]| {
    for e in elements(donnees).unwrap_or_default() {
        assert!(donnees.get(e.debut..e.debut + e.taille).is_some());
    }
});
