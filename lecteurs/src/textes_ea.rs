//! Les textes des jeux d'EA, dans un flux quelconque : tables « LOCH/LOCL » de HP4, tables « TX » de HP6. Formats
//! décrits dans `docs/formats/textes_ea.md`.

use crate::Octets;

const TEXTES_MAX: usize = 100_000;
const EMPREINTES: &[u8] = b"\x19\x05\x04\x20";
const TX: &[u8] = b"TX  \x01\0\0\0";
const TX_TAILLE_MAX: usize = 8192;

/// Les positions de `motif` dans le flux, sans recouvrement.
fn positions<'a>(flux: &'a [u8], motif: &'a [u8]) -> impl Iterator<Item = usize> + 'a {
    let mut p = 0;
    std::iter::from_fn(move || {
        let trouve = p + flux.get(p..)?.windows(motif.len()).position(|f| f == motif)?;
        p = trouve + motif.len();
        Some(trouve)
    })
}

/// Le texte UTF-16 jusqu'à son zéro, ou jusqu'au bout.
fn utf16(d: &[u8]) -> String {
    let unites: Vec<u16> =
        d.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&u| u != 0).collect();
    String::from_utf16_lossy(&unites)
}

/// La plus grande table LOCH/LOCL du flux : ses textes, par rang ; vide s'il n'y en a pas.
pub fn textes_loc(flux: &[u8]) -> Vec<String> {
    let mut meilleure = Vec::new();
    for p in positions(flux, b"LOCH") {
        if let Some(textes) = table_loc(flux, p + 0x14, meilleure.len()) {
            meilleure = textes;
        }
    }
    meilleure
}

/// Les textes de la table LOCL en `debut`, si elle en a plus de `plus_de`.
fn table_loc(flux: &[u8], debut: usize, plus_de: usize) -> Option<Vec<String>> {
    let table = flux.get(debut..)?;
    let nombre = Octets(table).u32(12).ok().filter(|_| table.starts_with(b"LOCL"))?;
    if nombre <= plus_de || nombre >= TEXTES_MAX || 16 + 4 * nombre > table.len() {
        return None;
    }
    // Des rangs qui visent tous le même long texte rempliraient la mémoire.
    let mut reste = 16 * flux.len();
    let mut textes = Vec::with_capacity(nombre);
    for i in 0..nombre {
        let texte = utf16(table.get(Octets(table).u32(16 + 4 * i).ok()?..).unwrap_or_default());
        reste = reste.checked_sub(texte.len())?;
        textes.push(texte);
    }
    Some(textes)
}

/// Les paires (empreinte de la clé, rang du texte) d'un flux de HP4 ; vide sans ce bloc.
pub fn rangs_loc(flux: &[u8]) -> Vec<(u32, u32)> {
    let paires = |p: usize| {
        let nombre = Octets(flux).u32(p + 4).ok()?;
        let octets = flux.get(p + 8..(p + 8).checked_add(nombre.checked_mul(8)?)?)?;
        let mot = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        Some(octets.chunks_exact(8).map(|c| (mot(c), mot(&c[4..]))).collect())
    };
    positions(flux, EMPREINTES).next().and_then(paires).unwrap_or_default()
}

/// Les textes de toutes les tables TX d'un flux de HP6 : (empreinte de la clé, texte), dans l'ordre.
pub fn textes_tx(flux: &[u8]) -> Vec<(u32, String)> {
    let mut textes = Vec::new();
    for p in positions(flux, TX) {
        let mut q = p + TX.len();
        while let (Ok(cle), Ok(taille)) = (Octets(flux).u32(q), Octets(flux).u32(q + 4)) {
            if !(2..=TX_TAILLE_MAX).contains(&taille) || taille % 2 != 0 {
                break;
            }
            let Some(brut) = flux.get(q + 8..q + 8 + taille) else { break };
            textes.push((cle as u32, utf16(brut)));
            q += 16 + taille;
        }
    }
    textes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mots(valeurs: &[u32]) -> Vec<u8> {
        valeurs.iter().flat_map(|v| v.to_le_bytes()).collect()
    }

    fn u16s(texte: &str) -> Vec<u8> {
        texte.encode_utf16().flat_map(u16::to_le_bytes).collect()
    }

    fn loc(textes: &[&str]) -> Vec<u8> {
        let mut table = [b"LOCL".to_vec(), mots(&[0, 0, textes.len() as u32])].concat();
        let (mut rangs, mut corps) = (Vec::new(), Vec::new());
        for t in textes {
            rangs.push((16 + 4 * textes.len() + corps.len()) as u32);
            corps.extend(u16s(&format!("{t}\0")));
        }
        table.extend([mots(&rangs), corps].concat());
        [b"LOCH".to_vec(), vec![0; 16], table].concat()
    }

    #[test]
    fn plus_grande_table_loc() {
        let d = [vec![9; 3], loc(&["un"]), loc(&["Été", "", "Dobby"]), loc(&["x", "y"])].concat();
        assert_eq!(textes_loc(&d), ["Été", "", "Dobby"]);
        assert!(textes_loc(b"LOCH").is_empty() && textes_loc(&loc(&["a"])[..38]).is_empty());
        // Un rang hors du flux donne un texte vide ; mille rangs vers un long texte, rien.
        let mut d = loc(&["un"]);
        d[36..40].copy_from_slice(&[0xFF; 4]);
        assert_eq!(textes_loc(&d), [""]);
        let bombe =
            [b"LOCH".to_vec(), vec![0; 16], b"LOCL".to_vec(), mots(&[0, 0, 1000]), mots(&[4016; 1000]), vec![65; 9000]];
        assert!(textes_loc(&bombe.concat()).is_empty());
    }

    #[test]
    fn rangs() {
        let d = [vec![0; 5], EMPREINTES.to_vec(), mots(&[2, 0xAB, 7, 0xCD, 8])].concat();
        assert_eq!(rangs_loc(&d), [(0xAB, 7), (0xCD, 8)]);
        assert!(rangs_loc(&d[..d.len() - 1]).is_empty() && rangs_loc(&[]).is_empty());
        assert!(rangs_loc(&[EMPREINTES.to_vec(), mots(&[u32::MAX])].concat()).is_empty());
    }

    #[test]
    fn tables_tx() {
        let texte = |cle, t: &str| [mots(&[cle, u16s(t).len() as u32]), u16s(t), vec![0; 8]].concat();
        let d = [TX.to_vec(), texte(5, "Fée\0"), texte(6, "a\0b\0"), mots(&[7, 3]), TX.to_vec(), texte(8, "c\0")];
        let d = d.concat();
        let lus = textes_tx(&d);
        assert_eq!(lus.last(), Some(&(8, "c".to_string())));
        assert!(lus.contains(&(6, "a".to_string())));
        assert!(textes_tx(&d[..12]).is_empty());
    }
}
