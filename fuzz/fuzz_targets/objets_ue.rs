//! Les objets d'un paquet Unreal : des octets quelconques donnent une erreur, jamais une panique ni une boucle.
#![no_main]

use lecteurs::objets_ue::{index_compact, Paquet};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|donnees: &[u8]| {
    let _ = index_compact(donnees, donnees.len() / 2);
    let _ = Paquet::texte(donnees);
    let Ok(p) = Paquet::lire(donnees) else { return };
    // Des propriétés lues n'importe où, puis les objets que les tables annoncent.
    let _ = p.proprietes(donnees, donnees.len() / 2, donnees.len());
    let _ = p.classes(donnees, "");
    let _ = p.musique(donnees);
    for e in p.tables.exports.iter().take(8) {
        let classe = p.nom_objet(e.classe).unwrap_or_default();
        let _ = p.valeurs_du_premier(donnees, classe);
        let n = p.tables.noms.len() as i64;
        let nom = &p.tables.noms[e.nom.rem_euclid(n) as usize];
        let _ = (p.parent(nom), p.proprietes_de(donnees, nom), p.objet(donnees, nom, classe));
        let _ = p.texture_32(donnees, nom);
        if let Ok(Some(t)) = p.texture(donnees, nom) {
            assert_eq!((t.indices.len(), t.palette.len()), (t.largeur * t.hauteur, 256));
        }
    }
    for i in -8..8 {
        let _ = p.paquet_de(i);
    }
});
