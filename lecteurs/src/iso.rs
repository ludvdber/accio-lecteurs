//! Les images de disque ISO 9660 et Joliet : `.iso` en secteurs de 2 048 octets, `.bin` et `.img` en secteurs bruts de
//! 2 352. La liste des fichiers et le contenu des secteurs, en lecture seule. Format décrit dans `docs/formats/iso.md`.

use std::collections::HashSet;
use std::io::{self, Read, Seek, SeekFrom};

pub const SECTEUR: u64 = 2048;
const SECTEUR_BRUT: u64 = 2352;
const PREMIER_DESCRIPTEUR: u64 = 16;
const DOSSIER: u8 = 0x02;
/// Le fichier continue dans l'enregistrement suivant (plus de 4 Gio).
const SUITE: u8 = 0x80;
// Bien au-dessus de tout vrai disque ; au-delà, l'image est abîmée ou fabriquée, et la lire viderait la mémoire.
const DOSSIER_MAX: u32 = 1 << 24;
const ENTREES_MAX: usize = 200_000;
const CHEMIN_MAX: usize = 1024;

/// Un fichier du disque : son chemin (séparateur `/`), et ses étendues (premier secteur, octets).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entree {
    pub chemin: String,
    pub etendues: Vec<(u32, u32)>,
}

struct Enregistrement {
    nom: String,
    secteur: u32,
    octets: u32,
    drapeaux: u8,
}

/// Une image ouverte.
pub struct Image<R> {
    r: R,
    pas: u64,
    decalage: u64,
    racine: (u32, u32),
    joliet: bool,
}

fn refus<T>(message: &str) -> io::Result<T> {
    Err(io::Error::new(io::ErrorKind::InvalidData, message))
}

fn u32_a(d: &[u8], p: usize) -> u32 {
    u32::from_le_bytes([d[p], d[p + 1], d[p + 2], d[p + 3]])
}

fn nom_iso(brut: &[u8]) -> String {
    let nom: String = brut.iter().take_while(|&&b| b != b';').map(|&b| char::from(b)).collect();
    nom.trim_end_matches('.').to_string()
}

fn nom_joliet(brut: &[u8]) -> String {
    let mots: Vec<u16> = brut.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
    let mut nom = String::from_utf16_lossy(&mots);
    if brut.len() % 2 == 1 {
        nom.push(char::REPLACEMENT_CHARACTER);
    }
    nom.split(';').next().unwrap_or_default().to_string()
}

impl<R: Read + Seek> Image<R> {
    /// Reconnaît la taille des secteurs et trouve la racine, Joliet d'abord. `InvalidData` pour un autre fichier.
    pub fn ouvrir(mut r: R) -> io::Result<Self> {
        r.seek(SeekFrom::Start(0))?;
        let mut tete = Vec::new();
        r.by_ref().take(16).read_to_end(&mut tete)?;
        let brut = tete.len() >= 12 && tete[0] == 0 && tete[11] == 0 && tete[1..11].iter().all(|&b| b == 0xFF);
        let (pas, decalage) = match (brut, tete.get(15)) {
            (true, Some(2)) => (SECTEUR_BRUT, 24),
            (true, _) => (SECTEUR_BRUT, 16),
            _ => (SECTEUR, 0),
        };
        let mut image = Image { r, pas, decalage, racine: (0, 0), joliet: false };
        let mut primaire = None;
        for n in PREMIER_DESCRIPTEUR..PREMIER_DESCRIPTEUR + 32 {
            let d = image.secteurs(n, 1)?;
            if d.len() < SECTEUR as usize || &d[1..6] != b"CD001" {
                break;
            }
            let racine = (u32_a(&d, 158), u32_a(&d, 166));
            if d[0] == 2 && [b"%/@", b"%/C", b"%/E"].iter().any(|e| &d[88..91] == *e) {
                (image.racine, image.joliet) = (racine, true);
                return Ok(image);
            }
            if d[0] == 1 && primaire.is_none() {
                primaire = Some(racine);
            }
            if d[0] == 255 {
                break;
            }
        }
        let Some(racine) = primaire else { return refus("aucun descripteur de volume ISO 9660") };
        image.racine = racine;
        Ok(image)
    }

    /// Le contenu de `nombre` secteurs à partir de `premier` ; plus court si l'image s'arrête avant.
    pub fn secteurs(&mut self, premier: u64, nombre: u64) -> io::Result<Vec<u8>> {
        let mut lu = Vec::new();
        let (Some(debut), Some(taille)) = (premier.checked_mul(self.pas), nombre.checked_mul(self.pas)) else {
            return refus("secteur hors de toute image");
        };
        self.r.seek(SeekFrom::Start(debut))?;
        self.r.by_ref().take(taille).read_to_end(&mut lu)?;
        if self.pas == SECTEUR {
            return Ok(lu);
        }
        let (d, f) = (self.decalage as usize, (self.decalage + SECTEUR) as usize);
        let mut out = Vec::with_capacity(lu.len());
        for s in lu.chunks(SECTEUR_BRUT as usize) {
            out.extend_from_slice(&s[d.min(s.len())..f.min(s.len())]);
        }
        Ok(out)
    }

    /// Les entrées d'un dossier, sans `.` ni `..`.
    fn dossier(&mut self, premier: u32, longueur: u32) -> io::Result<Vec<Enregistrement>> {
        if longueur > DOSSIER_MAX {
            return refus("un dossier démesuré");
        }
        let mut d = self.secteurs(u64::from(premier), u64::from(longueur).div_ceil(SECTEUR))?;
        d.truncate(longueur as usize);
        let (mut out, mut p) = (Vec::new(), 0);
        while p < d.len() {
            let taille = usize::from(d[p]);
            if taille == 0 {
                // Un enregistrement ne déborde jamais d'un secteur : la suite est au secteur suivant.
                p = (p / SECTEUR as usize + 1) * SECTEUR as usize;
                continue;
            }
            if taille < 34 || p + 33 > d.len() || 33 + usize::from(d[p + 32]) > taille {
                return refus("un dossier abîmé");
            }
            let brut = &d[p + 33..d.len().min(p + 33 + usize::from(d[p + 32]))];
            if brut != [0] && brut != [1] {
                out.push(Enregistrement {
                    nom: if self.joliet { nom_joliet(brut) } else { nom_iso(brut) },
                    secteur: u32_a(&d, p + 2),
                    octets: u32_a(&d, p + 10),
                    drapeaux: d[p + 25],
                });
            }
            p += taille;
        }
        Ok(out)
    }

    /// Tous les fichiers du disque, dossiers parcourus en profondeur, triés par chemin sans la casse.
    pub fn fichiers(&mut self) -> io::Result<Vec<Entree>> {
        let mut trouves: Vec<Entree> = Vec::new();
        let mut a_voir = vec![(String::new(), self.racine.0, self.racine.1)];
        let (mut nombre, mut vus) = (0, HashSet::new());
        while let Some((prefixe, secteur, octets)) = a_voir.pop() {
            if !vus.insert(secteur) {
                continue; // une boucle dans un disque abîmé ne doit pas tourner sans fin
            }
            let mut suite: Option<Entree> = None;
            for e in self.dossier(secteur, octets)? {
                let chemin = format!("{prefixe}{}", e.nom);
                nombre += 1;
                if nombre > ENTREES_MAX || chemin.chars().count() > CHEMIN_MAX {
                    return refus("trop de fichiers ou de dossiers");
                }
                if e.drapeaux & DOSSIER != 0 {
                    a_voir.push((chemin + "/", e.secteur, e.octets));
                    continue;
                }
                let place = (e.secteur, e.octets);
                match &mut suite {
                    Some(s) if s.chemin == chemin => s.etendues.push(place),
                    _ => trouves.extend(suite.replace(Entree { chemin, etendues: vec![place] })),
                }
                if e.drapeaux & SUITE == 0 {
                    trouves.extend(suite.take());
                }
            }
            trouves.extend(suite);
        }
        trouves.sort_by_cached_key(|e| e.chemin.to_lowercase());
        Ok(trouves)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn enregistrement(nom: &[u8], secteur: u32, octets: u32, drapeaux: u8) -> Vec<u8> {
        let mut e = vec![0u8; 33];
        e[2..6].copy_from_slice(&secteur.to_le_bytes());
        e[10..14].copy_from_slice(&octets.to_le_bytes());
        e[25] = drapeaux;
        e[32] = nom.len() as u8;
        e.extend(nom);
        e.resize(e.len().next_multiple_of(2), 0);
        e[0] = e.len() as u8;
        e
    }

    fn poser(d: &mut Vec<u8>, secteur: usize, octets: &[u8]) {
        let p = secteur * SECTEUR as usize;
        d.resize(d.len().max(p + SECTEUR as usize), 0);
        d[p..p + octets.len()].copy_from_slice(octets);
    }

    fn descripteur(genre: u8, racine: u32) -> Vec<u8> {
        let mut v = vec![0u8; SECTEUR as usize];
        v[0] = genre;
        v[1..6].copy_from_slice(b"CD001");
        v[88..91].copy_from_slice(if genre == 2 { b"%/E" } else { b"\0\0\0" });
        v[156..190].copy_from_slice(&enregistrement(&[0], racine, SECTEUR as u32, DOSSIER));
        v
    }

    fn disque() -> Vec<u8> {
        let mut d = Vec::new();
        poser(&mut d, 16, &descripteur(1, 20));
        poser(&mut d, 17, &descripteur(255, 0));
        let racine = [
            enregistrement(&[0], 20, 2048, DOSSIER),
            enregistrement(&[1], 20, 2048, DOSSIER),
            enregistrement(b"Z.TXT;1", 22, 5, 0),
            enregistrement(b"SOUS", 21, 2048, DOSSIER),
            enregistrement(b"GROS.;1", 23, 2048, SUITE),
            enregistrement(b"GROS.;1", 24, 1, 0),
        ];
        poser(&mut d, 20, &racine.concat());
        // Le sous-dossier se contient lui-même : la boucle s'arrête.
        poser(&mut d, 21, &[enregistrement(b"SOUS", 21, 2048, DOSSIER), enregistrement(b"A", 22, 5, 0)].concat());
        poser(&mut d, 22, b"salut");
        poser(&mut d, 24, b"!");
        d
    }

    fn liste(d: &[u8]) -> Vec<(String, Vec<(u32, u32)>)> {
        let mut i = Image::ouvrir(Cursor::new(d)).unwrap();
        i.fichiers().unwrap().into_iter().map(|e| (e.chemin, e.etendues)).collect()
    }

    #[test]
    fn fichiers_et_secteurs() {
        let d = disque();
        let attendu = vec![
            ("GROS".to_string(), vec![(23, 2048), (24, 1)]),
            ("SOUS/A".to_string(), vec![(22, 5)]),
            ("Z.TXT".to_string(), vec![(22, 5)]),
        ];
        assert_eq!(liste(&d), attendu);
        // Le même disque en secteurs bruts, MODE1 puis MODE2.
        for (mode, tete) in [(1u8, 16usize), (2, 24)] {
            let mut b = Vec::new();
            for s in d.chunks(SECTEUR as usize) {
                let mut un = vec![0xFFu8; tete];
                (un[0], un[11], un[15]) = (0, 0, mode);
                un.extend(s);
                un.resize(SECTEUR_BRUT as usize, 0);
                b.extend(un);
            }
            assert_eq!(liste(&b), attendu);
            assert!(Image::ouvrir(Cursor::new(&b)).unwrap().secteurs(22, 1).unwrap().starts_with(b"salut"));
        }
    }

    #[test]
    fn joliet_d_abord() {
        let mut d = disque();
        poser(&mut d, 17, &descripteur(2, 25));
        let nom: Vec<u8> = "Été;1".encode_utf16().flat_map(u16::to_be_bytes).collect();
        poser(&mut d, 25, &enregistrement(&nom, 22, 5, 0));
        assert_eq!(liste(&d), vec![("Été".to_string(), vec![(22, 5)])]);
    }

    #[test]
    fn abime() {
        assert!(Image::ouvrir(Cursor::new([0u8; 100])).is_err());
        let mut d = disque();
        d[20 * 2048] = 10;
        assert!(Image::ouvrir(Cursor::new(&d)).unwrap().fichiers().is_err());
        let mut d = disque();
        d[16 * 2048 + 166..][..4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(Image::ouvrir(Cursor::new(&d)).unwrap().fichiers().is_err());
        assert_eq!(Image::ouvrir(Cursor::new(&disque())).unwrap().secteurs(9999, 3).unwrap(), b"");
    }
}
