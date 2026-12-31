#![no_main]
//! Les joueurs de Quidditch : modèle, squelette et mouvements d'un contenu quelconque, sans panique.
use lecteurs::modeles_qwc;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|donnees: &[u8]| {
    let _ = modeles_qwc::modele(donnees, 0);
    let _ = modeles_qwc::squelette(donnees, 2);
    let _ = modeles_qwc::mouvements(donnees, &[String::new(), "v".to_string()]);
});
