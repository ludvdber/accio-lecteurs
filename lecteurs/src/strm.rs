//! Les flux STRM d'EA (`.str`, `.shd`, `.ffs` de HP5 et HP6) : la liste de leurs éléments. Format décrit dans
//! `docs/formats/strm.md`.

use crate::{erreur, plus, Erreur, Octets, Resultat};

/// Un élément du flux : son type (0x6B43 : un modèle FPM), son nom, sa place dans le flux.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    pub genre: u16,
    pub nom: String,
    pub debut: usize,
    pub taille: usize,
}

/// L'étiquette d'un bloc, écrite à l'envers dans le fichier (« MRTS »), et sa taille, en-tête compris.
fn bloc(d: &Octets<'_>, p: usize) -> Resultat<([u8; 4], usize)> {
    Ok(((d.u32(p)? as u32).to_be_bytes(), d.u32(p + 4)?))
}

/// Les éléments d'un flux complet, dans l'ordre.
pub fn elements(flux: &[u8]) -> Resultat<Vec<Element>> {
    let d = Octets(flux);
    if bloc(&d, 0)? != (*b"STRM", flux.len()) {
        return erreur("pas un flux STRM complet");
    }
    let (mut trouves, mut p) = (Vec::new(), 8);
    while p + 8 <= flux.len() {
        let (etiquette, taille) = bloc(&d, p)?;
        if etiquette != *b"AGRP" || taille < 8 {
            break;
        }
        let (mut q, fin) = (p + 8, plus(p, taille)?);
        while q + 8 <= fin {
            let (etiquette, taille) = bloc(&d, q)?;
            if etiquette == *b"ASET" {
                let (debut, taille) = (d.u32(q + 24)?, d.u32(q + 28)?);
                if plus(debut, taille)? > flux.len() {
                    return erreur("élément hors du flux");
                }
                trouves.push(Element { genre: d.u16(q + 12)?, nom: d.chaine(d.u32(q + 32)?)?, debut, taille });
                d.u32(q + 36)?;
            }
            if taille < 8 {
                return Err(Erreur("bloc vide".into()));
            }
            q += taille;
        }
        p = fin;
    }
    Ok(trouves)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flux() -> Vec<u8> {
        let mut d = b"MRTS\0\0\0\0PRGA\x30\0\0\0TESA\x28\0\0\0".to_vec();
        d.extend([1, 0, 0, 0, 0x43, 0x6B, 0, 0]);
        for v in [0u32, 0, 61, 3, 56, 0] {
            d.extend(v.to_le_bytes());
        }
        d.extend(b"ron\0\0FPM");
        d[4] = d.len() as u8;
        d
    }

    #[test]
    fn un_element() {
        let d = flux();
        let lus = elements(&d).unwrap();
        assert_eq!(lus, vec![Element { genre: 0x6B43, nom: "ron".into(), debut: 61, taille: 3 }]);
        assert_eq!(&d[lus[0].debut..][..lus[0].taille], b"FPM");
    }

    #[test]
    fn abime() {
        let d = flux();
        for n in 0..d.len() {
            assert!(elements(&d[..n]).is_err(), "coupé à {n}");
        }
        // Élément hors du flux ; bloc de taille nulle, qui tournerait sans fin.
        for (p, v) in [(44, 200), (20, 0)] {
            let mut d = flux();
            d[p] = v;
            assert!(elements(&d).is_err(), "octet {p}");
        }
    }
}
