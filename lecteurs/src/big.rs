//! Les archives « BIGF » et « BIG4 » d'EA (`data.big`, `movies.big`, `music.big` : HP4 à HP6) : la table des
//! entrées, jamais leur contenu. Format décrit dans `docs/formats/archives_ea.md`.

use std::io::{self, Read, Seek, SeekFrom};

/// Bien au-dessus des vraies archives (quelques milliers d'entrées).
const ENTREES_MAX: usize = 100_000;
const TABLE_MAX: usize = 1 << 26;

/// Une entrée : son nom tel quel (latin-1, `\` ou `/`), sa position et sa taille dans l'archive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entree {
    pub nom: String,
    pub debut: u64,
    pub taille: u64,
}

fn u32_gros(b: &[u8]) -> u32 {
    u32::from_be_bytes([b[0], b[1], b[2], b[3]])
}

/// Les entrées de l'archive, dans l'ordre de sa table ; None si ce n'est pas une archive BIG. Une table
/// tronquée rend ce qui s'y lit en entier.
pub fn entrees<R: Read + Seek>(r: &mut R) -> io::Result<Option<Vec<Entree>>> {
    r.seek(SeekFrom::Start(0))?;
    let mut tete = Vec::with_capacity(16);
    r.by_ref().take(16).read_to_end(&mut tete)?;
    if tete.len() < 16 || !(tete.starts_with(b"BIGF") || tete.starts_with(b"BIG4")) {
        return Ok(None);
    }
    let (nombre, taille) = (u32_gros(&tete[8..]) as usize, u32_gros(&tete[12..]) as usize);
    if nombre > ENTREES_MAX || !(16..=TABLE_MAX).contains(&taille) {
        return Ok(None);
    }
    let mut table = Vec::new();
    r.by_ref().take(taille as u64 - 16).read_to_end(&mut table)?;
    let mut out = Vec::new();
    let mut reste = table.as_slice();
    for _ in 0..nombre {
        let Some((position, suite)) = reste.split_at_checked(8) else { break };
        let Some(fin) = suite.iter().position(|&b| b == 0) else { break };
        out.push(Entree {
            nom: suite[..fin].iter().map(|&b| char::from(b)).collect(),
            debut: u64::from(u32_gros(position)),
            taille: u64::from(u32_gros(&position[4..])),
        });
        reste = &suite[fin + 1..];
    }
    Ok(Some(out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn archive(noms: &[&[u8]], nombre: u32) -> Vec<u8> {
        let mut table = Vec::new();
        for (i, nom) in noms.iter().enumerate() {
            table.extend((100 + i as u32).to_be_bytes());
            table.extend(7u32.to_be_bytes());
            table.extend(*nom);
            table.push(0);
        }
        let mut d = b"BIGF".to_vec();
        d.extend(0u32.to_le_bytes());
        d.extend(nombre.to_be_bytes());
        d.extend((16 + table.len() as u32).to_be_bytes());
        d.extend(table);
        d
    }

    #[test]
    fn lit_la_table() {
        let e = entrees(&mut Cursor::new(archive(&[b"a\\b.vp6", b"\xe9.str"], 2))).unwrap().unwrap();
        assert_eq!(e[0], Entree { nom: "a\\b.vp6".into(), debut: 100, taille: 7 });
        assert_eq!(e[1].nom, "é.str");
    }

    #[test]
    fn table_tronquee_ou_autre_fichier() {
        assert_eq!(entrees(&mut Cursor::new(archive(&[b"a", b"b"], 9))).unwrap().unwrap().len(), 2);
        let entier = archive(&[b"a", b"bcd"], 2);
        assert_eq!(entrees(&mut Cursor::new(&entier[..entier.len() - 1])).unwrap().unwrap().len(), 1);
        assert_eq!(entrees(&mut Cursor::new(b"BIGF")).unwrap(), None);
        assert_eq!(entrees(&mut Cursor::new([0u8; 64])).unwrap(), None);
        assert_eq!(entrees(&mut Cursor::new(archive(&[], u32::MAX))).unwrap(), None);
    }
}
