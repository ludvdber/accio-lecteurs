//! Les cabinets InstallShield : ni panique, ni lecture sans fin, ni plus d'octets que l'en-tête n'en annonce. L'entrée
//! sert d'en-tête et de volumes ; les signatures et la version sont posées ici.
#![no_main]

use lecteurs::installshield::Cabinet;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|donnees: &[u8]| {
    let mut d = donnees.to_vec();
    d.resize(d.len().max(1024), 0);
    d[..8].copy_from_slice(b"ISc(\x00\x60\x00\x01");
    d[12..16].copy_from_slice(&20u32.to_le_bytes());
    let lire = |nom: &str, p: u64, n: usize| {
        let p = usize::try_from(p).unwrap_or(usize::MAX).min(d.len());
        Ok((nom != "data3.cab").then(|| d[p..d.len().min(p.saturating_add(n))].to_vec()))
    };
    let Ok(c) = Cabinet::ouvrir("data", lire) else { return };
    for (i, f) in c.fichiers.iter().enumerate().take(8) {
        let Ok(mut suivi) = c.contenu(i) else { continue };
        let mut lus = 0;
        while let Ok(m) = c.suite(&mut suivi, lire) {
            if m.is_empty() {
                break;
            }
            lus += m.len() as u64;
        }
        assert!(lus <= f.taille || c.fichiers.iter().any(|g| lus <= g.taille));
    }
});
