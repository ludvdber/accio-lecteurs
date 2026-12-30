//! Les blocs SHPI : chaque image nommée se lit ou se refuse, et a 4 octets par pixel.
#![no_main]

use lecteurs::shpi;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|donnees: &[u8]| {
    for (nom, q) in shpi::noms(donnees) {
        assert!(!nom.is_empty());
        if let Some((l, h, pixels)) = shpi::image(donnees, q, 64) {
            assert_eq!(pixels.len(), l * h * 4);
        }
    }
    let _ = shpi::image(donnees, 0, 64);
    for q in shpi::uniques(donnees, *b"BEAN").into_iter().chain([0]) {
        if let Some((l, h, pixels)) = shpi::image_palette(donnees, q) {
            assert_eq!(pixels.len(), l * h * 4);
        }
    }
});
