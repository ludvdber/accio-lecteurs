//! Les flux audio « SCHl » d'EA rangés dans une archive (musiques `.mus`, banques `.sdt` de HP4 à HP6) : où chacun
//! commence et finit. Rien n'est décodé. Format décrit dans `docs/formats/archives_ea.md`.

use std::io::{self, BufReader, Read, Seek, SeekFrom};

const PAS: u64 = 1 << 16;
const EN_TETE_ADAT_MAX: u64 = 1 << 20;

/// Un flux tamponné qui sait où il est : avancer d'un petit bloc ne relit pas le disque.
struct Place<R> {
    r: BufReader<R>,
    pos: u64,
}

impl<R: Read + Seek> Place<R> {
    fn new(r: R) -> io::Result<Self> {
        let mut r = BufReader::new(r);
        r.seek(SeekFrom::Start(0))?;
        Ok(Place { r, pos: 0 })
    }

    /// Jusqu'à `n` octets à partir de `debut`, moins si le fichier s'arrête avant.
    fn lire(&mut self, debut: u64, n: u64, tampon: &mut Vec<u8>) -> io::Result<()> {
        match i64::try_from(i128::from(debut) - i128::from(self.pos)) {
            Ok(saut) => self.r.seek_relative(saut)?,
            Err(_) => drop(self.r.seek(SeekFrom::Start(debut))?),
        }
        tampon.clear();
        self.pos = debut + self.r.by_ref().take(n).read_to_end(tampon)? as u64;
        Ok(())
    }
}

fn chercher(tampon: &[u8]) -> Option<u64> {
    tampon.windows(4).position(|f| f == b"SCHl").map(|k| k as u64)
}

fn u32_petit(b: &[u8]) -> u64 {
    u64::from(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// (début, taille) de chaque flux `SCHl`…`SCEl` entier entre `debut` et `fin` ; le remplissage entre deux flux est
/// sauté. `premier` : s'arrêter au premier.
pub fn flux<R: Read + Seek>(r: R, debut: u64, fin: u64, premier: bool) -> io::Result<Vec<(u64, u64)>> {
    parcourir(&mut Place::new(r)?, debut, fin, premier)
}

fn parcourir<R: Read + Seek>(place: &mut Place<R>, debut: u64, fin: u64, premier: bool) -> io::Result<Vec<(u64, u64)>> {
    let mut out = Vec::new();
    let (mut pos, mut ouvert) = (debut, None);
    let mut t = Vec::new();
    while pos.checked_add(8).is_some_and(|p| p <= fin) {
        place.lire(pos, 8, &mut t)?;
        if t.len() < 8 {
            break;
        }
        let (tete, taille) = (t.starts_with(b"SCHl"), u32_petit(&t[4..]));
        if tete {
            ouvert = Some(pos);
        }
        // Un bloc ne se suit que s'il ouvre un flux ou continue un flux ouvert.
        let suivi = tete || (ouvert.is_some() && t.starts_with(b"SC"));
        if taille < 8 || taille > fin - pos || !suivi {
            place.lire(pos + 1, PAS.min(fin - pos - 1), &mut t)?;
            match chercher(&t) {
                Some(k) => {
                    pos += 1 + k;
                    ouvert = None;
                }
                None if t.len() < 4 => break,
                // Les pas se recouvrent de 3 octets : un « SCHl » coupé entre deux pas se retrouve.
                None => pos += t.len() as u64 - 3,
            }
            continue;
        }
        let dernier = t.starts_with(b"SCEl");
        pos += taille;
        if let (true, Some(d)) = (dernier, ouvert) {
            out.push((d, pos - d));
            ouvert = None;
            if premier {
                break;
            }
        }
    }
    Ok(out)
}

/// Le flux qui commence en `debut`, juste là ou derrière un en-tête `ADAT` (banques de HP6) ; None sinon.
pub fn flux_a<R: Read + Seek>(r: R, debut: u64, fin: u64) -> io::Result<Option<(u64, u64)>> {
    let mut place = Place::new(r)?;
    let mut t = Vec::new();
    place.lire(debut, 12, &mut t)?;
    let mut tete = debut;
    if t.len() == 12 && t.starts_with(b"ADAT") {
        let fenetre = u32_petit(&t[8..]) + 0x200;
        if fenetre > EN_TETE_ADAT_MAX {
            return Ok(None);
        }
        place.lire(debut, fenetre, &mut t)?;
        let Some(k) = chercher(&t) else { return Ok(None) };
        tete += k;
    } else if !t.starts_with(b"SCHl") {
        return Ok(None);
    }
    Ok(parcourir(&mut place, tete, fin, true)?.first().copied().filter(|f| f.0 == tete))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn bloc(nom: &[u8], charge: usize) -> Vec<u8> {
        let mut b = nom.to_vec();
        b.extend((8 + charge as u32).to_le_bytes());
        b.resize(8 + charge, 0x55);
        b
    }

    fn un(charge: usize) -> Vec<u8> {
        [bloc(b"SCHl", 32), bloc(b"SCCl", 4), bloc(b"SCDl", charge), bloc(b"SCEl", 0)].concat()
    }

    #[test]
    fn flux_et_remplissage_a_toutes_les_coupures() {
        for ecart in [0, 1, 37, PAS as usize - 6, PAS as usize - 2, PAS as usize - 1, PAS as usize, PAS as usize + 2] {
            let d = [un(100), vec![0; ecart], un(300)].concat();
            let n = d.len() as u64;
            let f = flux(Cursor::new(&d), 0, n, false).unwrap();
            assert_eq!(f, vec![(0, un(100).len() as u64), (n - un(300).len() as u64, un(300).len() as u64)], "{ecart}");
            assert_eq!(flux(Cursor::new(&d), 0, n, true).unwrap().len(), 1);
            assert_eq!(flux(Cursor::new(&d), 0, n - 1, false).unwrap().len(), 1);
        }
    }

    #[test]
    fn derriere_un_en_tete_adat() {
        let mut d = b"ADAT".to_vec();
        d.extend([0u8; 4]);
        d.extend(0x10u32.to_le_bytes());
        d.resize(0x40, 0);
        d.extend(un(20));
        let n = d.len() as u64;
        assert_eq!(flux_a(Cursor::new(&d), 0, n).unwrap(), Some((0x40, n - 0x40)));
        assert_eq!(flux_a(Cursor::new(&d), 0x40, n).unwrap(), Some((0x40, n - 0x40)));
        assert_eq!(flux_a(Cursor::new(&d), 1, n).unwrap(), None);
        d[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(flux_a(Cursor::new(&d), 0, n).unwrap(), None);
    }
}
