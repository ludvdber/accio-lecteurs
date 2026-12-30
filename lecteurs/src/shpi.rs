//! Les blocs d'images « SHPI » d'EA (HP4 à HP6) trouvés dans un flux quelconque : le nom complet de chaque image, et
//! ses pixels DXT au niveau de mip voulu. Format décrit dans `docs/formats/images.md`.

use std::collections::HashSet;

use crate::{dxt, Octets};

const DXT1: u8 = 0x60;
const DXT5: u8 = 0x62;
const NOM: u8 = 0x70;
const COTE_MAX: usize = 4096;

/// Le nom complet de chaque image des blocs SHPI du flux, et la position de son en-tête. Un nom répété garde sa
/// première place.
pub fn noms(flux: &[u8]) -> Vec<(String, usize)> {
    let o = Octets(flux);
    let (mut out, mut vus) = (Vec::new(), HashSet::new());
    let mut p = 0;
    while let Some(k) = flux.get(p..).and_then(|reste| reste.windows(4).position(|f| f == b"SHPI")) {
        p += k;
        if p + 16 > flux.len() {
            break;
        }
        let nombre = o.u32(p + 8).unwrap_or(0);
        if (1..512).contains(&nombre) && p + 16 + 8 * nombre <= flux.len() {
            for i in 0..nombre {
                let Ok(saut) = o.u32(p + 20 + 8 * i) else { continue };
                let q = p + saut;
                if let Some(nom) = nom(flux, q).filter(|n| !n.is_empty()) {
                    if vus.insert(nom.clone()) {
                        out.push((nom, q));
                    }
                }
            }
        }
        p += 4;
    }
    out
}

/// Le nom porté par le bloc attaché 0x70 de l'image dont l'en-tête est en q.
fn nom(flux: &[u8], q: usize) -> Option<String> {
    let mut r = q;
    for _ in 0..8 {
        let b = flux.get(r..r.checked_add(16)?)?;
        if r != q && b[0] & 0x7F == NOM {
            let texte = &flux[r + 4..flux.len().min(r + 260)];
            let fin = texte.iter().position(|&c| c == 0)?;
            return Some(texte[..fin].iter().map(|&c| char::from(c)).collect());
        }
        let saut = usize::from(b[1]) | usize::from(b[2]) << 8 | usize::from(b[3]) << 16;
        if saut == 0 {
            return None;
        }
        r += saut;
    }
    None
}

/// L'image DXT1 ou DXT5 dont l'en-tête est en q, au premier niveau de mip qui tient dans `cote_max` : (largeur,
/// hauteur, pixels B V R A). None pour un autre codage, des côtés qui ne sont pas des multiples de 4, ou une image
/// tronquée.
pub fn image(flux: &[u8], q: usize, cote_max: usize) -> Option<(usize, usize, Vec<u8>)> {
    let b = flux.get(q..q.checked_add(16)?)?;
    let code = b[0] & 0x7F;
    if code != DXT1 && code != DXT5 {
        return None;
    }
    let (mut l, mut h) = (usize::from(u16::from_le_bytes([b[4], b[5]])), usize::from(u16::from_le_bytes([b[6], b[7]])));
    if !(4..=COTE_MAX).contains(&l) || !(4..=COTE_MAX).contains(&h) || l % 4 != 0 || h % 4 != 0 {
        return None;
    }
    let bloc = if code == DXT1 { 8 } else { 16 };
    let mut debut = q + 16;
    for _ in 0..b[15] >> 4 {
        if l.max(h) <= cote_max || (l / 2) % 4 != 0 || (h / 2) % 4 != 0 {
            break;
        }
        debut += (l / 4) * (h / 4) * bloc;
        (l, h) = (l / 2, h / 2);
    }
    let donnees = flux.get(debut..debut + (l / 4) * (h / 4) * bloc)?;
    dxt::decoder(donnees, l, h, code == DXT1).ok().map(|pixels| (l, h, pixels))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un SHPI d'une image DXT1 de 16 × 16 à deux niveaux (16 blanc, 8 noir), nommée « carte ».
    fn petit() -> Vec<u8> {
        let mut d = vec![0xAA; 5];
        let p = d.len();
        d.extend(b"SHPI\0\0\0\0\x01\0\0\0G354abcd");
        d.extend(24u32.to_le_bytes());
        let pixels = 16 * 8 + 4 * 8;
        let saut = (16 + pixels) as u32;
        d.extend((u32::from(DXT1) | 0x80 | saut << 8).to_le_bytes());
        d.extend([16, 0, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0x10]);
        d.extend([[0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0]; 16].concat());
        d.extend([0u8; 32]);
        d.extend(u32::from(NOM).to_le_bytes());
        d.extend(b"carte\0\0\0\0\0\0\0");
        assert_eq!(noms(&d), vec![("carte".to_string(), p + 24)]);
        d
    }

    #[test]
    fn nom_et_niveaux() {
        let d = petit();
        let q = noms(&d)[0].1;
        let (l, h, pixels) = image(&d, q, 128).unwrap();
        assert_eq!((l, h, &pixels[..4]), (16, 16, &[255u8, 255, 255, 255][..]));
        let (l, h, pixels) = image(&d, q, 8).unwrap();
        assert_eq!((l, h, &pixels[..3]), (8, 8, &[0u8, 0, 0][..]));
    }

    #[test]
    fn abime() {
        let d = petit();
        let q = noms(&d)[0].1;
        assert!(noms(&d[..d.len() - 12]).is_empty());
        assert!(image(&d[..q + 40], q, 128).is_none());
        assert!(image(&d, usize::MAX, 128).is_none());
        let mut autre = d.clone();
        autre[q + 4] = 6;
        assert!(image(&autre, q, 128).is_none());
        autre[q] = 0x7B;
        assert!(image(&autre, q, 128).is_none());
    }
}
