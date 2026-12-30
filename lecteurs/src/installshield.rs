//! Les cabinets InstallShield 6 et suivants (`data1.hdr`, `data1.cab`, `data2.cab`…) des CD de HP1 et HP2 : la liste
//! des fichiers et leur contenu, sans lancer l'installeur. Format décrit dans `docs/formats/installshield.md`.
//!
//! Les cabinets se lisent par une fonction `(nom, position, octets)` qui rend les octets, moins à la fin du fichier,
//! ou `None` si ce fichier manque : ils peuvent ainsi rester dans une image de disque.

use std::collections::HashMap;
use std::io;
use std::sync::{Mutex, PoisonError};

use miniz_oxide::inflate::core::{decompress, inflate_flags, DecompressorOxide};
use miniz_oxide::inflate::TINFLStatus;

const SIGNATURE: u32 = 0x2863_5349;
const TAILLE_COMMUN: usize = 20;
const TAILLE_FICHIER: usize = 0x57;
const NB_LISTES: usize = 71;

const SCINDE: u16 = 1;
const BROUILLE: u16 = 2;
const COMPRESSE: u16 = 4;
const INVALIDE: u16 = 8;
const LIEN_PRECEDENT: u8 = 1;

const MORCEAU: u64 = 1 << 20;
// Bien au-dessus des vrais cabinets (970 fichiers) : au-delà, l'en-tête est abîmé ou fabriqué.
const ENTETE_MAX: usize = 1 << 24;
const FICHIERS_MAX: usize = 50_000;
const DOSSIERS_MAX: usize = 1 << 16;
const MAILLONS_MAX: usize = 2_000;
const NOM_MAX: usize = 1_024;

/// Un fichier de la table du cabinet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fichier {
    /// `dossier/nom`, séparateur `/`.
    pub chemin: String,
    /// Le groupe de fichiers de l'éditeur (`Component_2`…).
    pub groupe: String,
    pub taille: u64,
    pub md5: [u8; 16],
    /// Faux pour une entrée vide ou effacée : elle n'a pas de contenu.
    pub valide: bool,
    compressee: u64,
    position: u64,
    drapeaux: u16,
    volume: u16,
    precedent: Option<u32>,
}

#[derive(Debug, Clone, Copy)]
struct Volume {
    premier: u64,
    dernier: u64,
    premiere_part: (u64, u64),
    derniere_part: (u64, u64),
}

/// Un jeu de cabinets : l'en-tête lu, le contenu à la demande.
#[derive(Debug)]
pub struct Cabinet {
    pub fichiers: Vec<Fichier>,
    /// Groupe → dossier d'origine dans l'arbre du jeu (`..\Maps` devient `Maps`).
    pub origines: HashMap<String, String>,
    base: String,
    volumes: Mutex<HashMap<u16, Volume>>,
}

/// Le contenu d'un fichier en cours de lecture ([`Cabinet::suite`]).
#[derive(Debug)]
pub struct Contenu {
    index: usize,
    volume: u16,
    /// Ce qui reste à lire dans le volume en cours : (position, octets).
    part: (u64, u64),
    /// Octets stockés à lire après cette part.
    stockes: u64,
    /// Octets que l'en-tête annonce encore.
    annonces: u64,
    tampon: Vec<u8>,
}

fn refus<T>(message: impl Into<String>) -> io::Result<T> {
    Err(io::Error::new(io::ErrorKind::InvalidData, message.into()))
}

fn octets<const N: usize>(d: &[u8], p: usize) -> io::Result<[u8; N]> {
    match d.get(p..).and_then(|r| r.first_chunk()) {
        Some(b) => Ok(*b),
        None => refus("en-tête tronqué"),
    }
}

fn u16_a(d: &[u8], p: usize) -> io::Result<u16> {
    octets(d, p).map(u16::from_le_bytes)
}

fn u32_a(d: &[u8], p: usize) -> io::Result<usize> {
    octets(d, p).map(|b| u32::from_le_bytes(b) as usize)
}

fn u64_a(d: &[u8], p: usize) -> io::Result<u64> {
    octets(d, p).map(u64::from_le_bytes)
}

/// Windows-1252 de 0x80 à 0x9F ; `\0` : sans caractère.
const CP1252: [char; 32] = [
    '€', '\0', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\0', 'Ž', '\0', '\0', '‘', '’', '“', '”', '•',
    '–', '—', '˜', '™', 'š', '›', 'œ', '\0', 'ž', 'Ÿ',
];

/// La chaîne terminée par un zéro en `p`, en Windows-1252.
fn chaine(d: &[u8], p: usize) -> io::Result<String> {
    let reste = d.get(p..).unwrap_or_default();
    let Some(fin) = reste.iter().take(NOM_MAX).position(|&b| b == 0) else { return refus("un nom sans fin") };
    let lue: Option<String> = reste[..fin]
        .iter()
        .map(|&b| match b {
            0x80..=0x9F => Some(CP1252[usize::from(b - 0x80)]).filter(|&c| c != '\0'),
            _ => Some(char::from(b)),
        })
        .collect();
    lue.map_or_else(|| refus("un nom hors de Windows-1252"), Ok)
}

fn majeure(version: usize) -> usize {
    match version >> 24 {
        1 => (version >> 12) & 0xF,
        2 | 4 => (version & 0xFFFF) / 100,
        _ => 0,
    }
}

/// La position du descripteur de chaque maillon des listes chaînées rangées en `listes`.
fn maillons(d: &[u8], desc: usize, listes: usize) -> io::Result<Vec<usize>> {
    let mut trouves = Vec::new();
    for i in 0..NB_LISTES {
        let mut maillon = u32_a(d, listes + 4 * i)?;
        while maillon != 0 {
            if trouves.len() == MAILLONS_MAX {
                return refus("une liste de l'en-tête ne finit pas");
            }
            trouves.push(desc + u32_a(d, desc + maillon + 4)?);
            maillon = u32_a(d, desc + maillon + 8)?;
        }
    }
    Ok(trouves)
}

/// (nom, premier fichier, dernier fichier) de chaque groupe.
fn groupes(d: &[u8], desc: usize) -> io::Result<Vec<(String, usize, usize)>> {
    let lire = |p| Ok((chaine(d, desc + u32_a(d, p)?)?, u32_a(d, p + 0x16)?, u32_a(d, p + 0x1A)?));
    maillons(d, desc, desc + 0x3E)?.into_iter().map(lire).collect()
}

/// Le composant `<Data>\Component_2` porte à +0x1C le dossier d'où l'éditeur a pris les fichiers du groupe
/// `Component_2`, relatif au dossier `System` du jeu.
fn origines(d: &[u8], desc: usize) -> io::Result<HashMap<String, String>> {
    let mut trouvees = HashMap::new();
    for p in maillons(d, desc, desc + 0x3E + 4 * NB_LISTES)? {
        let (nom, origine) = (u32_a(d, p)?, u32_a(d, p + 0x1C)?);
        if nom != 0 && origine != 0 {
            let nom = chaine(d, desc + nom)?;
            let origine = chaine(d, desc + origine)?.replace('\\', "/");
            let origine = origine.strip_prefix("../").unwrap_or(&origine).trim_matches('/');
            trouvees.insert(nom.rsplit('\\').next().unwrap_or_default().to_string(), origine.to_string());
        }
    }
    Ok(trouvees)
}

fn fichier(d: &[u8], table: usize, p: usize, dossiers: &[String]) -> io::Result<Fichier> {
    let (drapeaux, position, nom) = (u16_a(d, p)?, u64_a(d, p + 18)?, u32_a(d, p + 0x3A)?);
    let nom = if nom == 0 { String::new() } else { chaine(d, table + nom)? };
    let lie = octets::<1>(d, p + 0x54)?[0] & LIEN_PRECEDENT != 0;
    Ok(Fichier {
        valide: drapeaux & INVALIDE == 0 && !nom.is_empty() && position != 0,
        chemin: match dossiers.get(usize::from(u16_a(d, p + 0x3E)?)) {
            Some(dossier) if !dossier.is_empty() => format!("{dossier}/{nom}"),
            _ => nom,
        },
        groupe: String::new(),
        taille: u64_a(d, p + 2)?,
        md5: octets(d, p + 26)?,
        compressee: u64_a(d, p + 10)?,
        position,
        drapeaux,
        volume: u16_a(d, p + 0x55)?,
        precedent: if lie { Some(u32::from_le_bytes(octets(d, p + 0x4C)?)) } else { None },
    })
}

impl Cabinet {
    /// Lit l'en-tête, `<base>1.hdr` ou à défaut `<base>1.cab`. `InvalidData` pour un autre fichier.
    pub fn ouvrir<L>(base: &str, lire: L) -> io::Result<Self>
    where
        L: Fn(&str, u64, usize) -> io::Result<Option<Vec<u8>>>,
    {
        let d = match lire(&format!("{base}1.hdr"), 0, ENTETE_MAX)? {
            Some(d) => d,
            None => match lire(&format!("{base}1.cab"), 0, ENTETE_MAX)? {
                Some(d) => d,
                None => return refus(format!("ni {base}1.hdr ni {base}1.cab")),
            },
        };
        if u32_a(&d, 0)? != SIGNATURE as usize {
            return refus("ce n'est pas un cabinet InstallShield");
        }
        let version = majeure(u32_a(&d, 4)?);
        if version < 6 {
            return refus(format!("InstallShield {version} : seul le format 6 et suivants est lu"));
        }
        let desc = u32_a(&d, 12)?;
        let champ = |i: usize| u32_a(&d, desc + 0x0C + 4 * i);
        let (table, nb_dossiers, nb_fichiers) = (desc + champ(0)?, champ(4)?, champ(7)?);
        let premier = table + champ(8)?;
        if nb_dossiers > DOSSIERS_MAX || nb_fichiers > FICHIERS_MAX {
            return refus("trop de fichiers ou de dossiers");
        }
        let dossiers: Vec<String> = (0..nb_dossiers)
            .map(|i| Ok(chaine(&d, table + u32_a(&d, table + 4 * i)?)?.replace('\\', "/")))
            .collect::<io::Result<_>>()?;
        let groupes = groupes(&d, desc)?;
        let fichiers = (0..nb_fichiers)
            .map(|i| {
                let mut f = fichier(&d, table, premier + i * TAILLE_FICHIER, &dossiers)?;
                if let Some((nom, _, _)) = groupes.iter().find(|(_, a, b)| (*a..=*b).contains(&i)) {
                    f.groupe.clone_from(nom);
                }
                Ok(f)
            })
            .collect::<io::Result<_>>()?;
        let origines = origines(&d, desc)?;
        Ok(Cabinet { fichiers, origines, base: base.to_string(), volumes: Mutex::default() })
    }

    /// Le contenu du fichier `index` de la table, à lire par [`Cabinet::suite`]. Un fichier lié prend celui qu'il
    /// désigne.
    pub fn contenu(&self, index: usize) -> io::Result<Contenu> {
        let mut i = index;
        for _ in 0..=self.fichiers.len() {
            let Some(f) = self.fichiers.get(i) else { break };
            let Some(precedent) = f.precedent else {
                if f.drapeaux & BROUILLE != 0 {
                    return refus(format!("{} : fichier brouillé, non géré", f.chemin));
                }
                let (volume, stockes, annonces) = (f.volume, f.compressee, f.taille);
                return Ok(Contenu { index: i, volume, part: (0, 0), stockes, annonces, tampon: Vec::new() });
            };
            i = precedent as usize;
        }
        refus("un fichier lié à rien")
    }

    /// Le morceau suivant, décompressé ; vide à la fin. Jamais plus que la taille annoncée par l'en-tête.
    pub fn suite<L>(&self, c: &mut Contenu, lire: L) -> io::Result<Vec<u8>>
    where
        L: Fn(&str, u64, usize) -> io::Result<Option<Vec<u8>>>,
    {
        let f = &self.fichiers[c.index];
        loop {
            if c.part.1 == 0 {
                if c.stockes == 0 {
                    return if c.tampon.is_empty() {
                        Ok(Vec::new())
                    } else {
                        refus(format!("{} : des octets en trop en fin de flux", f.chemin))
                    };
                }
                self.part_suivante(c, &lire)?;
            }
            let nom = format!("{}{}.cab", self.base, c.volume);
            let lu = lire(&nom, c.part.0, c.part.1.min(MORCEAU) as usize)?.unwrap_or_default();
            if lu.is_empty() || lu.len() as u64 > c.part.1 {
                return refus(format!("{} : {nom} tronqué", f.chemin));
            }
            c.part = (c.part.0 + lu.len() as u64, c.part.1 - lu.len() as u64);
            if c.part.1 == 0 {
                c.volume = c.volume.wrapping_add(1);
            }
            let out = if f.drapeaux & COMPRESSE == 0 { lu } else { c.decompresser(lu, &f.chemin)? };
            if out.len() as u64 > c.annonces {
                return refus(format!("{} : plus long que l'en-tête ne le dit", f.chemin));
            }
            c.annonces -= out.len() as u64;
            if !out.is_empty() {
                return Ok(out);
            }
        }
    }

    /// Où le fichier continue : un fichier scindé a une part en fin de volume, une autre au début du suivant.
    fn part_suivante<L>(&self, c: &mut Contenu, lire: &L) -> io::Result<()>
    where
        L: Fn(&str, u64, usize) -> io::Result<Option<Vec<u8>>>,
    {
        let f = &self.fichiers[c.index];
        let v = self.volume(c.volume, lire)?;
        let mut part = (f.position, c.stockes);
        if f.drapeaux & SCINDE != 0 {
            if c.index as u64 == v.dernier && v.derniere_part.0 != 0x7FFF_FFFF {
                part = v.derniere_part;
            } else if c.index as u64 == v.premier {
                part = v.premiere_part;
            }
        }
        part.1 = part.1.min(c.stockes);
        if part.1 == 0 || part.0.checked_add(part.1).is_none() {
            return refus(format!("{} : volume {} sans donnée pour ce fichier", f.chemin, c.volume));
        }
        (c.part, c.stockes) = (part, c.stockes - part.1);
        Ok(())
    }

    fn volume<L>(&self, numero: u16, lire: &L) -> io::Result<Volume>
    where
        L: Fn(&str, u64, usize) -> io::Result<Option<Vec<u8>>>,
    {
        // Le verrou n'est jamais tenu pendant une lecture : elle peut passer par Python.
        let connus = || self.volumes.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(v) = connus().get(&numero) {
            return Ok(*v);
        }
        let nom = format!("{}{numero}.cab", self.base);
        let Some(d) = lire(&nom, 0, TAILLE_COMMUN + 64)? else { return refus(format!("{nom} manque")) };
        if u32_a(&d, 0)? != SIGNATURE as usize {
            return refus(format!("{nom} : mauvaise signature"));
        }
        let champ = |i: usize| u64_a(&d, TAILLE_COMMUN + 4 * i);
        let v = Volume {
            premier: u32_a(&d, TAILLE_COMMUN + 8)? as u64,
            dernier: u32_a(&d, TAILLE_COMMUN + 12)? as u64,
            premiere_part: (champ(4)?, champ(8)?),
            derniere_part: (champ(10)?, champ(14)?),
        };
        connus().insert(numero, v);
        Ok(v)
    }
}

impl Contenu {
    /// Les blocs entiers de ce qui est lu (« longueur u16, flux deflate brut »), décompressés ; le reste attend.
    fn decompresser(&mut self, lu: Vec<u8>, chemin: &str) -> io::Result<Vec<u8>> {
        self.tampon.extend(lu);
        let (mut out, mut p) = (Vec::new(), 0);
        while let Some(n) = self.tampon.get(p..p + 2).map(|b| usize::from(u16::from_le_bytes([b[0], b[1]]))) {
            let Some(bloc) = self.tampon.get(p + 2..p + 2 + n) else { break };
            if !gonfler(bloc, &mut out, self.annonces) {
                return refus(format!("{chemin} : bloc abîmé"));
            }
            p += 2 + n;
        }
        self.tampon.drain(..p);
        Ok(out)
    }
}

/// Ajoute à `out` un flux deflate brut, avec ou sans bloc final. Faux s'il est abîmé, ou si `out` dépasse `max`.
fn gonfler(bloc: &[u8], out: &mut Vec<u8>, max: u64) -> bool {
    let drapeaux = inflate_flags::TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF | inflate_flags::TINFL_FLAG_HAS_MORE_INPUT;
    let (mut d, mut lus, mut fin) = (Box::<DecompressorOxide>::default(), 0, out.len());
    out.resize(fin + (4 * bloc.len()).max(1 << 16), 0);
    loop {
        let (etat, pris, ecrits) = decompress(&mut d, &bloc[lus..], out, fin, drapeaux);
        (lus, fin) = (lus + pris, fin + ecrits);
        match etat {
            TINFLStatus::HasMoreOutput if fin as u64 <= max => out.resize(2 * out.len(), 0),
            TINFLStatus::Done | TINFLStatus::NeedsMoreInput => {
                out.truncate(fin);
                return true;
            }
            _ => return false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use miniz_oxide::deflate::compress_to_vec;

    const DESC: usize = 20;
    const TABLE: usize = 0x300;

    struct Faux {
        nom: &'static str,
        stocke: Vec<u8>,
        taille: u64,
        drapeaux: u16,
        lien: Option<u32>,
    }

    fn poser(d: &mut [u8], p: usize, octets: &[u8]) {
        d[p..p + octets.len()].copy_from_slice(octets);
    }

    fn poser_u32(d: &mut [u8], p: usize, v: usize) {
        poser(d, p, &(v as u32).to_le_bytes());
    }

    fn bloc(clair: &[u8]) -> Vec<u8> {
        let z = compress_to_vec(clair, 9);
        [&(z.len() as u16).to_le_bytes()[..], &z].concat()
    }

    fn faux(nom: &'static str, stocke: Vec<u8>, taille: u64) -> Faux {
        Faux { nom, stocke, taille, drapeaux: COMPRESSE, lien: None }
    }

    type Fichiers = HashMap<String, Vec<u8>>;

    /// `data1.hdr` et `data1.cab`, un groupe `Component_2` venu de `..\Maps`, un dossier `System`.
    fn cabinet(fichiers: &[Faux]) -> Fichiers {
        let mut volume = vec![0u8; TAILLE_COMMUN + 64];
        poser_u32(&mut volume, 0, SIGNATURE as usize);
        let debut_noms = 4 + fichiers.len() * TAILLE_FICHIER;
        let (mut noms, mut entrees) = (b"System\0".to_vec(), Vec::new());
        for f in fichiers {
            let mut e = vec![0u8; TAILLE_FICHIER];
            poser(&mut e, 0, &f.drapeaux.to_le_bytes());
            poser(&mut e, 2, &f.taille.to_le_bytes());
            poser(&mut e, 10, &(f.stocke.len() as u64).to_le_bytes());
            poser(&mut e, 18, &(volume.len() as u64).to_le_bytes());
            poser_u32(&mut e, 0x3A, debut_noms + noms.len());
            poser_u32(&mut e, 0x4C, f.lien.unwrap_or(0) as usize);
            e[0x54] = u8::from(f.lien.is_some());
            e[0x55] = 1;
            noms.extend(f.nom.bytes().chain([0]));
            volume.extend(&f.stocke);
            entrees.extend(e);
        }
        let mut desc = vec![0u8; TABLE];
        for (i, v) in [(0, TABLE), (4, 1), (7, fichiers.len()), (8, 4)] {
            poser_u32(&mut desc, 0x0C + 4 * i, v);
        }
        // Un maillon de groupe puis un de composant, chacun suivi de son descripteur.
        for (liste, maillon) in [(0x3E, 0x280), (0x3E + 4 * NB_LISTES, 0x28C)] {
            poser_u32(&mut desc, liste, maillon);
            poser_u32(&mut desc, maillon + 4, if maillon == 0x280 { 0x298 } else { 0x2B8 });
        }
        poser_u32(&mut desc, 0x298, 0x2D8 + 7);
        poser_u32(&mut desc, 0x298 + 0x1A, fichiers.len());
        poser_u32(&mut desc, 0x2B8, 0x2D8);
        poser_u32(&mut desc, 0x2B8 + 0x1C, 0x2F8);
        poser(&mut desc, 0x2D8, b"<Data>\\Component_2\0");
        poser(&mut desc, 0x2F8, b"..\\Maps\0");
        let mut tete = Vec::new();
        for v in [SIGNATURE, 0x0100_6000, 0, DESC as u32, TABLE as u32] {
            tete.extend(v.to_le_bytes());
        }
        let hdr = [tete, desc, (debut_noms as u32).to_le_bytes().to_vec(), entrees, noms].concat();
        HashMap::from([("data1.hdr".into(), hdr), ("data1.cab".into(), volume)])
    }

    fn lecteur(f: &Fichiers) -> impl Fn(&str, u64, usize) -> io::Result<Option<Vec<u8>>> + '_ {
        |nom, p, n| {
            Ok(f.get(nom).map(|d| {
                let p = (p as usize).min(d.len());
                d[p..d.len().min(p + n)].to_vec()
            }))
        }
    }

    fn contenu(f: &Fichiers, index: usize) -> io::Result<Vec<u8>> {
        let c = Cabinet::ouvrir("data", lecteur(f))?;
        let (mut suivi, mut out) = (c.contenu(index)?, Vec::new());
        loop {
            let m = c.suite(&mut suivi, lecteur(f))?;
            if m.is_empty() {
                return Ok(out);
            }
            out.extend(m);
        }
    }

    #[test]
    fn liste_groupes_et_contenus() {
        let clair = b"noyau".repeat(100);
        let deux = [bloc(&clair), bloc(b"fin")].concat();
        let brut = Faux { drapeaux: 0, ..faux("Lisez.txt", b"salut".to_vec(), 5) };
        let lie = Faux { lien: Some(0), ..faux("Copie.u", vec![], 503) };
        let efface = Faux { drapeaux: INVALIDE, ..faux("x", vec![], 0) };
        let f = cabinet(&[faux("Core.u", deux, 503), brut, lie, efface]);
        let c = Cabinet::ouvrir("data", lecteur(&f)).unwrap();
        let liste: Vec<_> = c.fichiers.iter().map(|f| (f.chemin.as_str(), f.valide)).collect();
        assert_eq!(
            liste,
            [("System/Core.u", true), ("System/Lisez.txt", true), ("System/Copie.u", true), ("System/x", false)]
        );
        assert_eq!(c.fichiers[0].groupe, "Component_2");
        assert_eq!(c.origines["Component_2"], "Maps");
        let attendu = [&clair[..], b"fin"].concat();
        assert_eq!(contenu(&f, 0).unwrap(), attendu);
        assert_eq!(contenu(&f, 1).unwrap(), b"salut");
        assert_eq!(contenu(&f, 2).unwrap(), attendu);
    }

    #[test]
    fn un_fichier_scinde_sur_deux_volumes() {
        let clair: Vec<u8> = (0..60_000u32).map(|i| ((i * i) >> 7) as u8).collect();
        let stocke = bloc(&clair);
        let entier = Faux { drapeaux: COMPRESSE | SCINDE, ..faux("Gros.u", stocke.clone(), clair.len() as u64) };
        let mut f = cabinet(&[entier]);
        let (a, b) = stocke.split_at(stocke.len() / 3);
        let mut volumes = [f["data1.cab"][..TAILLE_COMMUN + 64].to_vec(), vec![0; TAILLE_COMMUN + 64]];
        poser_u32(&mut volumes[1], 0, SIGNATURE as usize);
        poser_u32(&mut volumes[1], TAILLE_COMMUN + 12, 9); // le dernier fichier du second volume est un autre
        for (v, part, champ) in [(0, a, 10), (1, b, 4)] {
            poser_u32(&mut volumes[v], TAILLE_COMMUN + 4 * champ, TAILLE_COMMUN + 64);
            poser_u32(&mut volumes[v], TAILLE_COMMUN + 4 * (champ + 4), part.len());
            volumes[v].extend(part);
        }
        let [un, deux] = volumes;
        f.insert("data1.cab".into(), un);
        assert!(contenu(&f, 0).unwrap_err().to_string().contains("data2.cab manque"));
        f.insert("data2.cab".into(), deux);
        assert_eq!(contenu(&f, 0).unwrap(), clair);
    }

    #[test]
    fn abimes() {
        let bombe = faux("a", bloc(&vec![0; 1 << 20]).repeat(8), 10);
        let boucle = Faux { lien: Some(0), ..faux("a", vec![1], 1) };
        let vers_rien = Faux { lien: Some(99), ..faux("a", vec![1], 1) };
        let deflate = faux("a", [&[20, 0][..], &[0xFF; 20]].concat(), 1);
        let coupe = faux("a", bloc(b"noyau")[..4].to_vec(), 5);
        let brouille = Faux { drapeaux: BROUILLE, ..faux("a", vec![1], 1) };
        for f in [bombe, boucle, vers_rien, deflate, coupe, brouille] {
            assert_eq!(contenu(&cabinet(&[f]), 0).unwrap_err().kind(), io::ErrorKind::InvalidData);
        }
        let bon = cabinet(&[faux("a", bloc(b"noyau"), 5)]);
        // Un maillon qui se désigne lui-même.
        let mut f = bon.clone();
        poser_u32(f.get_mut("data1.hdr").unwrap(), DESC + 0x280 + 8, 0x280);
        assert!(Cabinet::ouvrir("data", lecteur(&f)).is_err());
        // Toutes les coupures de l'en-tête et du volume : une erreur, jamais une panique.
        for (nom, pas) in [("data1.hdr", 1), ("data1.cab", 1)] {
            for n in (0..bon[nom].len()).step_by(pas) {
                let mut f = bon.clone();
                f.get_mut(nom).unwrap().truncate(n);
                assert!(contenu(&f, 0).is_err(), "{nom} coupé à {n}");
            }
        }
        assert!(Cabinet::ouvrir("data", |_: &str, _, _| Ok(None)).is_err());
    }

    #[test]
    fn versions_et_noms() {
        assert_eq!((majeure(0x0100_6000), majeure(0x0200_028A), majeure(0x0300_0000)), (6, 6, 0));
        assert_eq!(chaine(b"caf\xe9\x80\0suite", 0).unwrap(), "café€");
        assert!(chaine(b"\x81\0", 0).is_err() && chaine(&[b'a'; 5000], 0).is_err() && chaine(b"a", 9).is_err());
    }

    #[test]
    fn un_bloc_sans_fin_se_lit() {
        // Bloc stocké sans bloc final (`Z_SYNC_FLUSH`), comme `decompressobj` l'accepte.
        let mut out = Vec::new();
        assert!(gonfler(&[0, 3, 0, 0xFC, 0xFF, b'a', b'b', b'c'], &mut out, 3) && out == b"abc");
    }
}
