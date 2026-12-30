//! L'index d'une cinématique `.vp6` d'EA (HP4 à HP8) : la place des images complètes, celles où un lecteur peut
//! commencer. Aucune image n'est décodée. Format décrit dans `docs/formats/vp6.md`.

use std::io::{self, BufReader, Read, Seek, SeekFrom};

/// Un vrai `MVhd` fait 32 octets.
const ENTETE_MAX: u64 = 1 << 16;

/// L'en-tête d'une cinématique.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entete {
    /// Le bloc `MVhd` tel quel.
    pub brut: Vec<u8>,
    /// La cadence : images par seconde = `numerateur / denominateur`, jamais nuls.
    pub numerateur: u32,
    pub denominateur: u32,
    /// Le nombre d'images annoncé.
    pub images: u32,
}

/// L'en-tête seul ; None si ce n'est pas un `.vp6` d'EA.
pub fn entete<R: Read + Seek>(r: &mut R) -> io::Result<Option<Entete>> {
    r.seek(SeekFrom::Start(0))?;
    let mut brut = Vec::new();
    r.by_ref().take(32).read_to_end(&mut brut)?;
    if brut.len() < 32 || !brut.starts_with(b"MVhd") {
        return Ok(None);
    }
    let mot = |p: usize| u32::from_le_bytes([brut[p], brut[p + 1], brut[p + 2], brut[p + 3]]);
    let (taille, images, numerateur, denominateur) = (u64::from(mot(4)), mot(16), mot(24), mot(28));
    if !(32..=ENTETE_MAX).contains(&taille) || numerateur == 0 || denominateur == 0 {
        return Ok(None);
    }
    r.by_ref().take(taille - 32).read_to_end(&mut brut)?;
    Ok(Some(Entete { brut, numerateur, denominateur, images }))
}

/// Le nombre d'images du fichier et ses images complètes : (numéro d'image, position du bloc).
pub type Completes = (usize, Vec<(usize, u64)>);

/// L'en-tête, puis les blocs lus en sautant leur contenu.
pub fn index<R: Read + Seek>(r: R) -> io::Result<Option<(Entete, Completes)>> {
    let mut r = BufReader::with_capacity(4096, r);
    let Some(e) = entete(&mut r)? else { return Ok(None) };
    let mut pos = u64::from(u32::from_le_bytes([e.brut[4], e.brut[5], e.brut[6], e.brut[7]]));
    let (mut numero, mut completes) = (0, Vec::new());
    loop {
        r.seek(SeekFrom::Start(pos))?;
        let mut bloc = Vec::with_capacity(8);
        r.by_ref().take(8).read_to_end(&mut bloc)?;
        if bloc.len() < 8 {
            break;
        }
        let taille = u32::from_le_bytes([bloc[4], bloc[5], bloc[6], bloc[7]]);
        if taille < 8 {
            break;
        }
        if bloc.starts_with(b"MV0K") {
            completes.push((numero, pos));
        }
        if bloc.starts_with(b"MV0K") || bloc.starts_with(b"MV0F") {
            numero += 1;
        }
        pos += u64::from(taille);
    }
    Ok(Some((e, (numero, completes))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn film(blocs: &[&[u8; 4]]) -> Vec<u8> {
        let mut d = b"MVhd".to_vec();
        d.extend(32u32.to_le_bytes());
        d.resize(16, 0);
        d.extend((blocs.len() as u32).to_le_bytes());
        d.resize(24, 0);
        d.extend(25u32.to_le_bytes());
        d.extend(1u32.to_le_bytes());
        for (i, b) in blocs.iter().enumerate() {
            d.extend(*b);
            d.extend((8 + i as u32).to_le_bytes());
            d.resize(d.len() + i, 0x11);
        }
        d
    }

    #[test]
    fn images_completes() {
        let (e, (n, k)) = index(Cursor::new(film(&[b"MV0K", b"MV0F", b"SCDl", b"MV0K"]))).unwrap().unwrap();
        assert_eq!((e.numerateur, e.denominateur, e.images, e.brut.len()), (25, 1, 4, 32));
        assert_eq!((n, k), (3, vec![(0, 32), (2, 32 + 8 + 9 + 10)]));
    }

    #[test]
    fn autre_fichier() {
        assert!(index(Cursor::new(b"MVhd")).unwrap().is_none());
        let mut d = film(&[b"MV0K"]);
        d[28] = 0;
        assert!(index(Cursor::new(&d)).unwrap().is_none());
        d[28] = 1;
        d[36] = 3; // un bloc de moins de 8 octets arrête la lecture
        assert_eq!(index(Cursor::new(&d)).unwrap().unwrap().1, (0, vec![]));
    }
}
