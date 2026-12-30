//! Les images de disque : ni panique ni parcours sans fin. Les 16 premiers secteurs sont fabriqués ici, sinon une
//! image devrait faire 32 Kio avant d'être lue.
#![no_main]

use lecteurs::iso::Image;
use libfuzzer_sys::fuzz_target;
use std::io::Cursor;

fuzz_target!(|donnees: &[u8]| {
    let mut d = vec![0u8; 16 * 2048];
    d.extend_from_slice(donnees);
    d.resize(d.len().max(19 * 2048), 0);
    // Une étiquette ISO valide, et la racine dans les octets fournis.
    d[16 * 2048 + 1..16 * 2048 + 6].copy_from_slice(b"CD001");
    d[16 * 2048 + 158..16 * 2048 + 162].copy_from_slice(&17u32.to_le_bytes());
    if let Ok(mut image) = Image::ouvrir(Cursor::new(d)) {
        if let Ok(fichiers) = image.fichiers() {
            assert!(fichiers.iter().all(|f| !f.etendues.is_empty()));
        }
    }
    let _ = Image::ouvrir(Cursor::new(donnees));
});
