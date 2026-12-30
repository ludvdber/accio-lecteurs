//! Les objets d'un paquet Unreal 1 ou 2 (HP1 à HP3, sauvegardes comprises) : leurs propriétés étiquetées, imbriquées
//! dans un paquet Unreal 2, et les textures. Formats décrits dans `docs/formats/objets_unreal.md`.
//!
//! [`Paquet`] garde les tables, pas les octets : chaque lecture reçoit ceux du paquet.

use std::collections::HashMap;

use crate::paquet_ue::{Export, Tables};
use crate::ue::{lecteur, Lecteur};
use crate::{dxt, erreur, Erreur, Resultat};

const COTE_MAX: i32 = 2048;
/// Structures dans des tableaux dans des structures…
const PROFONDEUR_MAX: usize = 8;
/// Un cadre d'état (script en cours) précède les propriétés : les acteurs d'une sauvegarde le portent.
const CADRE: u32 = 0x0200_0000;

const OCTET: u8 = 1;
const ENTIER: u8 = 2;
const BOOLEEN: u8 = 3;
const REEL: u8 = 4;
const OBJET: u8 = 5;
const NOM: u8 = 6;
const CLASSE: u8 = 8;
const TABLEAU: u8 = 9;
const STRUCTURE: u8 = 10;
const CHAINE: u8 = 13;

// `ETextureFormat`.
const P8: u8 = 0;
const DXT1: u8 = 3;
const RGBA8: u8 = 5;
const DXT5: u8 = 8;

/// La valeur d'une propriété telle qu'écrite : un booléen n'a pas d'octets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Brute<'a> {
    Booleen(bool),
    Octets(&'a [u8]),
}

/// Une propriété étiquetée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Propriete<'a> {
    pub nom: &'a str,
    /// Rang dans un tableau statique, 0 sinon.
    pub indice: u32,
    pub genre: u8,
    pub valeur: Brute<'a>,
}

/// Une valeur décodée. `Octets` : un genre ou un contenu non relevé, laissé tel quel.
#[derive(Debug, Clone, PartialEq)]
pub enum Valeur<'a> {
    Booleen(bool),
    Entier(i32),
    Reel(f32),
    Texte(String),
    Structure(Vec<Lue<'a>>),
    Tableau(Vec<Vec<Lue<'a>>>),
    Octets(&'a [u8]),
}

/// Une propriété décodée : nom, rang, valeur.
pub type Lue<'a> = (&'a str, u32, Valeur<'a>);

/// Une texture en 256 couleurs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palettee<'a> {
    pub largeur: usize,
    pub hauteur: usize,
    /// Un octet par pixel.
    pub indices: &'a [u8],
    /// Toujours 256 couleurs (r, v, b, a), complétées en noir.
    pub palette: Vec<[u8; 4]>,
    /// L'indice 0 est transparent.
    pub masquee: bool,
}

/// Les tables d'un paquet, et le premier export de chaque nom.
#[derive(Debug, Clone)]
pub struct Paquet {
    pub tables: Tables,
    par_nom: HashMap<String, usize>,
}

fn rang(i: i64, n: usize) -> Resultat<usize> {
    let r = if i < 0 { i + n as i64 } else { i };
    usize::try_from(r).ok().filter(|&r| r < n).ok_or_else(|| Erreur("nom hors de la table".into()))
}

/// Le nom, les zéros de fin retirés ; en UTF-16 si la longueur est négative. None s'il ne se décode pas.
fn chaine(brut: &[u8]) -> Option<String> {
    let mut lec = lecteur(brut, 0, brut.len(), 0);
    let n = lec.index().ok()?;
    let reste = &brut[lec.p..];
    let octets = |n: u64| &reste[..reste.len().min(usize::try_from(n).unwrap_or(usize::MAX))];
    let lue = if n < 0 {
        let b = octets(2 * n.unsigned_abs());
        if b.len() % 2 == 1 {
            return None;
        }
        String::from_utf16(&b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()).ok()?
    } else {
        octets(n.unsigned_abs()).iter().map(|&b| char::from(b)).collect()
    };
    Some(lue.trim_end_matches('\0').to_string())
}

impl Paquet {
    pub fn lire(donnees: &[u8]) -> Resultat<Self> {
        let tables = Tables::lire(donnees)?;
        let mut par_nom = HashMap::new();
        for (i, e) in tables.exports.iter().enumerate() {
            par_nom.entry(tables.noms[rang(e.nom, tables.noms.len())?].clone()).or_insert(i);
        }
        Ok(Paquet { tables, par_nom })
    }

    fn nom(&self, i: i64) -> Resultat<&str> {
        rang(i, self.tables.noms.len()).map(|r| self.tables.noms[r].as_str())
    }

    /// Le nom d'un objet référencé : export si positif, import si négatif, vide pour 0.
    pub fn nom_objet(&self, r: i64) -> Resultat<&str> {
        let place = usize::try_from(r.unsigned_abs()).ok().and_then(|n| n.checked_sub(1));
        let nom = match (place, r < 0) {
            (None, _) => return Ok(""),
            (Some(i), true) => self.tables.imports.get(i).map(|o| o.nom),
            (Some(i), false) => self.tables.exports.get(i).map(|o| o.nom),
        };
        self.nom(nom.ok_or_else(|| Erreur("objet hors des tables".into()))?)
    }

    /// Le paquet d'où vient un import ; vide pour un export ou une référence hors table.
    pub fn paquet_de(&self, r: i64) -> &str {
        let import = |r: i64| if r < 0 { self.tables.imports.get(r.unsigned_abs() as usize - 1) } else { None };
        let Some(mut o) = import(r) else { return "" };
        for _ in 0..PROFONDEUR_MAX {
            let Some(dans) = import(i64::from(o.dans)) else { return self.nom(o.nom).unwrap_or_default() };
            o = dans;
        }
        ""
    }

    /// La classe dont hérite l'export `nom` ; vide s'il n'y en a pas.
    pub fn parent(&self, nom: &str) -> Resultat<&str> {
        self.par_nom.get(nom).map_or(Ok(""), |&i| self.nom_objet(self.tables.exports[i].parent))
    }

    /// Les classes définies ici dont le nom commence par `prefixe` (casse ignorée), avec leurs octets.
    pub fn classes<'a>(&'a self, d: &'a [u8], prefixe: &str) -> Vec<(&'a str, &'a [u8])> {
        let prefixe = prefixe.to_lowercase();
        let sienne = |e: &&Export| e.classe == 0 && e.taille > 0;
        self.tables
            .exports
            .iter()
            .filter(sienne)
            .filter_map(|e| {
                let nom = self.nom(e.nom).ok().filter(|n| n.to_lowercase().starts_with(&prefixe))?;
                let (debut, fin) = Self::place(e).ok()?;
                Some((nom, &d[debut.min(d.len())..fin.min(d.len())]))
            })
            .collect()
    }

    /// (début, fin) des données d'un export.
    fn place(e: &Export) -> Resultat<(usize, usize)> {
        let hors = || Erreur("objet hors du paquet".into());
        let debut = usize::try_from(e.position).map_err(|_| hors())?;
        let taille = usize::try_from(e.taille).map_err(|_| hors())?;
        Ok((debut, debut.checked_add(taille).ok_or_else(hors)?))
    }

    /// Les exports `nom` qui ont des données, dans l'ordre.
    fn homonymes<'a, 'n>(&'a self, nom: &'n str) -> impl Iterator<Item = &'a Export> + use<'a, 'n> {
        let premier = self.par_nom.get(nom).copied().unwrap_or(self.tables.exports.len());
        self.tables.exports[premier..].iter().filter(move |e| e.taille > 0 && self.nom(e.nom) == Ok(nom))
    }

    /// Le premier export `nom` de `classe` : HP3 donne le même nom à un modèle et à ses mouvements.
    fn export(&self, nom: &str, classe: &str) -> Resultat<Option<&Export>> {
        for e in self.homonymes(nom) {
            if self.nom_objet(e.classe)? == classe {
                return Ok(Some(e));
            }
        }
        Ok(None)
    }

    /// Les propriétés étiquetées à partir de `debut`, et la position après leur nom `None`.
    pub fn proprietes<'a>(&'a self, d: &'a [u8], debut: usize, fin: usize) -> Resultat<(Vec<Propriete<'a>>, usize)> {
        let mut lec = lecteur(d, debut, fin, self.tables.noms.len());
        let mut lues = Vec::new();
        while lec.p < fin {
            let nom = self.nom(lec.index()?)?;
            if nom == "None" {
                return Ok((lues, lec.p));
            }
            let info = lec.octet()?;
            let (genre, marque) = (info & 0x0F, info & 0x80 != 0);
            if genre == STRUCTURE {
                lec.index()?;
            }
            let taille = match (info >> 4) & 7 {
                code @ 0..=4 => [1, 2, 4, 12, 16][usize::from(code)],
                5 => usize::from(lec.octet()?),
                6 => usize::from(lec.octet()?) | usize::from(lec.octet()?) << 8,
                // Négative, elle ferait reculer la lecture : boucle sans fin.
                _ => usize::try_from(lec.i32()?).map_err(|_| Erreur("taille de propriété négative".into()))?,
            };
            if genre == BOOLEEN {
                // La valeur est le bit « tableau ».
                lues.push(Propriete { nom, indice: 0, genre, valeur: Brute::Booleen(marque) });
                lec.sauter(taille)?;
                continue;
            }
            let indice = if marque { indice(&mut lec)? } else { 0 };
            let octets = lec.p.checked_add(taille).and_then(|f| d.get(lec.p..f));
            let octets = octets.ok_or_else(|| Erreur("propriété hors du paquet".into()))?;
            lues.push(Propriete { nom, indice, genre, valeur: Brute::Octets(octets) });
            lec.sauter(taille)?;
        }
        erreur("propriétés sans fin")
    }

    fn imbriquees<'a>(&'a self, d: &'a [u8], debut: usize, profondeur: usize) -> Resultat<(Vec<Lue<'a>>, usize)> {
        if profondeur > PROFONDEUR_MAX {
            return erreur("imbrication trop profonde");
        }
        let (brutes, apres) = self.proprietes(d, debut, d.len())?;
        Ok((brutes.into_iter().map(|p| (p.nom, p.indice, self.valeur(&p, profondeur + 1))).collect(), apres))
    }

    fn valeur<'a>(&'a self, p: &Propriete<'a>, profondeur: usize) -> Valeur<'a> {
        match p.valeur {
            Brute::Booleen(b) => Valeur::Booleen(b),
            Brute::Octets(b) => self.decoder(p.genre, b, profondeur).unwrap_or(Valeur::Octets(b)),
        }
    }

    /// None pour un format non relevé : la valeur reste brute, jamais une lecture inventée.
    fn decoder<'a>(&'a self, genre: u8, b: &'a [u8], profondeur: usize) -> Option<Valeur<'a>> {
        let index = || lecteur(b, 0, b.len(), 0).index().ok();
        Some(match genre {
            ENTIER => Valeur::Entier(i32::from_le_bytes(b.try_into().ok()?)),
            OCTET if b.len() == 1 => Valeur::Entier(i32::from(b[0])),
            REEL => Valeur::Reel(f32::from_le_bytes(b.try_into().ok()?)),
            NOM => Valeur::Texte(self.nom(index()?).ok()?.to_string()),
            OBJET | CLASSE => Valeur::Texte(self.nom_objet(index()?).ok()?.to_string()),
            CHAINE => Valeur::Texte(chaine(b)?),
            STRUCTURE => {
                let (lues, fin) = self.imbriquees(b, 0, profondeur).ok()?;
                Valeur::Structure((fin == b.len()).then_some(lues)?)
            }
            TABLEAU => {
                let mut lec = lecteur(b, 0, b.len(), 0);
                let nombre = usize::try_from(lec.index().ok()?).ok().filter(|&n| n <= b.len())?;
                let (mut elements, mut p) = (Vec::new(), lec.p);
                for _ in 0..nombre {
                    let (lues, apres) = self.imbriquees(b, p, profondeur).ok()?;
                    elements.push(lues);
                    p = apres;
                }
                Valeur::Tableau((p == b.len()).then_some(elements)?)
            }
            _ => return None,
        })
    }

    /// Le texte d'une propriété chaîne ; None s'il ne se décode pas.
    pub fn texte(brut: &[u8]) -> Option<String> {
        chaine(brut)
    }

    /// (début des propriétés, fin) du premier objet de `classe`, le cadre d'état passé.
    fn premier(&self, d: &[u8], classe: &str) -> Resultat<Option<(usize, usize)>> {
        for e in self.tables.exports.iter().filter(|e| e.taille > 0) {
            if self.nom_objet(e.classe)? != classe {
                continue;
            }
            let (debut, fin) = Self::place(e)?;
            let mut lec = lecteur(d, debut, fin, 0);
            if e.drapeaux & CADRE != 0 {
                // Nœud, nœud d'état, masque (8 octets), action latente (4), puis la position dans le code si un nœud
                // est en cours.
                let noeud = lec.index()?;
                lec.index()?;
                lec.sauter(12)?;
                if noeud != 0 {
                    lec.index()?;
                }
            }
            return Ok(Some((lec.p, fin)));
        }
        Ok(None)
    }

    /// Les propriétés brutes du premier objet de `classe`. Unreal n'écrit que ce qui diffère du défaut.
    pub fn proprietes_du_premier<'a>(&'a self, d: &'a [u8], classe: &str) -> Resultat<Option<Vec<Propriete<'a>>>> {
        let Some((debut, fin)) = self.premier(d, classe)? else { return Ok(None) };
        Ok(Some(self.proprietes(d, debut, fin)?.0))
    }

    /// Comme [`Paquet::proprietes_du_premier`], valeurs décodées.
    pub fn valeurs_du_premier<'a>(&'a self, d: &'a [u8], classe: &str) -> Resultat<Option<Vec<Lue<'a>>>> {
        let brutes = self.proprietes_du_premier(d, classe)?;
        Ok(brutes.map(|l| l.into_iter().map(|p| (p.nom, p.indice, self.valeur(&p, 0))).collect()))
    }

    /// (classe, propriétés) du premier export `nom` qui a des données.
    pub fn proprietes_de<'a>(&'a self, d: &'a [u8], nom: &str) -> Resultat<Option<(&'a str, Vec<Propriete<'a>>)>> {
        let Some(e) = self.homonymes(nom).next() else { return Ok(None) };
        let (debut, fin) = Self::place(e)?;
        Ok(Some((self.nom_objet(e.classe)?, self.proprietes(d, debut, fin)?.0)))
    }

    /// Le premier morceau de musique du paquet : son format (« ogg », « it »…, en minuscules) et ses octets. Un objet
    /// qui a des propriétés n'en est pas un.
    pub fn musique<'a>(&self, d: &'a [u8]) -> Option<(String, &'a [u8])> {
        self.tables.exports.iter().filter(|e| e.taille > 0).find_map(|e| {
            let mut lec = lecteur(d, usize::try_from(e.position).ok()?, d.len(), self.tables.noms.len());
            // Un index négatif ne désigne aucun nom : `nom` le compterait depuis la fin de la table.
            let mut nom = || self.nom(lec.index().ok().filter(|&i| i >= 0)?).ok();
            if nom()? != "None" {
                return None;
            }
            let format = nom()?.to_lowercase();
            lec.i32().ok()?; // position de la fin du flux
            let taille = usize::try_from(lec.index().ok()?).ok().filter(|&n| n > 0)?;
            Some((format, d.get(lec.p..lec.p.checked_add(taille)?)?))
        })
    }

    /// (position après les propriétés, fin) de l'export `nom` de `classe`.
    pub fn objet(&self, d: &[u8], nom: &str, classe: &str) -> Resultat<Option<(usize, usize)>> {
        let Some(e) = self.export(nom, classe)? else { return Ok(None) };
        let (debut, fin) = Self::place(e)?;
        Ok(Some((self.proprietes(d, debut, fin)?.1, fin)))
    }

    /// Le format, le premier niveau (largeur, hauteur, octets) et les propriétés d'une texture ; None sans niveau.
    fn niveau<'a>(&'a self, d: &'a [u8], e: &Export) -> Resultat<Option<Niveau<'a>>> {
        let (debut, fin) = Self::place(e)?;
        let (props, apres) = self.proprietes(d, debut, fin)?;
        let mut lec = lecteur(d, apres, fin, 0);
        if lec.octet()? == 0 {
            return Ok(None);
        }
        lec.i32()?; // position de la fin du niveau
        let taille = usize::try_from(lec.index()?).map_err(|_| Erreur("taille de niveau négative".into()))?;
        let debut = lec.p;
        lec.sauter(taille)?;
        let Some(octets) = d.get(debut..lec.p) else { return Ok(None) };
        let (l, h) = (lec.i32()?, lec.i32()?);
        let bornes = 1..=COTE_MAX;
        if !bornes.contains(&l) || !bornes.contains(&h) || lec.p > fin {
            return Ok(None);
        }
        let format = match valeur_de(&props, "Format") {
            Some(Brute::Octets(&[f, ..])) => Some(f),
            _ => None,
        };
        Ok(Some(Niveau { format, largeur: l as usize, hauteur: h as usize, octets, props }))
    }

    /// La texture en 256 couleurs `nom` ; None si elle manque ou si elle est d'un autre format.
    pub fn texture<'a>(&'a self, d: &'a [u8], nom: &str) -> Resultat<Option<Palettee<'a>>> {
        let Some(e) = self.export(nom, "Texture")? else { return Ok(None) };
        let Some(n) = self.niveau(d, e)? else { return Ok(None) };
        if n.format.unwrap_or(P8) != P8 || n.octets.len() != n.largeur * n.hauteur {
            return Ok(None);
        }
        let Some(palette) = self.palette(d, valeur_de(&n.props, "Palette"))? else { return Ok(None) };
        let masquee = valeur_de(&n.props, "bMasked") == Some(Brute::Booleen(true));
        Ok(Some(Palettee { largeur: n.largeur, hauteur: n.hauteur, indices: n.octets, palette, masquee }))
    }

    /// La texture d'Unreal 2 `nom` (RGBA8, DXT1, DXT5) : (largeur, hauteur, pixels B V R A). Un même nom peut en porter
    /// plusieurs : la première lisible l'emporte.
    pub fn texture_32(&self, d: &[u8], nom: &str) -> Resultat<Option<(usize, usize, Vec<u8>)>> {
        for e in self.homonymes(nom) {
            if self.nom_objet(e.classe)? != "Texture" {
                continue;
            }
            let Some(n) = self.niveau(d, e)? else { continue };
            let (l, h) = (n.largeur, n.hauteur);
            let en_blocs = |octets| l % 4 == 0 && h % 4 == 0 && n.octets.len() == octets * l * h / 16;
            let pixels = match n.format {
                Some(RGBA8) if n.octets.len() == 4 * l * h => n.octets.to_vec(),
                Some(DXT1) if en_blocs(8) => dxt::decoder(n.octets, l, h, true)?,
                Some(DXT5) if en_blocs(16) => dxt::decoder(n.octets, l, h, false)?,
                _ => continue,
            };
            return Ok(Some((l, h, pixels)));
        }
        Ok(None)
    }

    fn palette(&self, d: &[u8], reference: Option<Brute<'_>>) -> Resultat<Option<Vec<[u8; 4]>>> {
        let Some(Brute::Octets(b)) = reference.filter(|r| *r != Brute::Octets(&[])) else { return Ok(None) };
        let r = lecteur(b, 0, b.len(), 0).index()?;
        let Some(e) = usize::try_from(r - 1).ok().and_then(|i| self.tables.exports.get(i)) else { return Ok(None) };
        if self.nom_objet(e.classe)? != "Palette" {
            return Ok(None);
        }
        let (debut, fin) = Self::place(e)?;
        let mut lec = lecteur(d, self.proprietes(d, debut, fin)?.1, fin, 0);
        let nombre = lec.index()?;
        if !(1..=256).contains(&nombre) {
            return Ok(None);
        }
        let brut = d.get(lec.p..lec.p + 4 * nombre as usize);
        Ok(brut.map(|b| {
            let mut couleurs: Vec<_> = b.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect();
            couleurs.resize(256, [0, 0, 0, 255]);
            couleurs
        }))
    }
}

struct Niveau<'a> {
    format: Option<u8>,
    largeur: usize,
    hauteur: usize,
    octets: &'a [u8],
    props: Vec<Propriete<'a>>,
}

fn valeur_de<'a>(props: &[Propriete<'a>], nom: &str) -> Option<Brute<'a>> {
    props.iter().find(|p| p.nom == nom).map(|p| p.valeur)
}

/// Le rang dans un tableau statique : 1, 2 ou 4 octets, poids fort d'abord, marqué par ses deux bits hauts.
fn indice(lec: &mut Lecteur<'_>) -> Resultat<u32> {
    let b = u32::from(lec.octet()?);
    let suivants = match b >> 6 {
        0 | 1 => return Ok(b),
        2 => 1,
        _ => 3,
    };
    let mut v = b & 0x3F;
    for _ in 0..suivants {
        v = v << 8 | u32::from(lec.octet()?);
    }
    Ok(v)
}

/// L'entier compact d'Unreal en `position` : (valeur, position après lui).
pub fn index_compact(octets: &[u8], position: usize) -> Resultat<(i64, usize)> {
    let mut lec = lecteur(octets, position, octets.len(), 0);
    Ok((lec.index()?, lec.p))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ue::tests::index;

    const NOMS: [&str; 14] = [
        "None",
        "Texture",
        "Palette",
        "Format",
        "bMasked",
        "Tex0",
        "Pal0",
        "harry",
        "Harry0",
        "Score",
        "Titre",
        "Liste",
        "Engine",
        "WCStarkey",
    ];

    fn n(nom: &str) -> i64 {
        NOMS.iter().position(|x| *x == nom).unwrap() as i64
    }

    /// Une propriété : nom, genre, taille sur un octet, contenu.
    fn prop(nom: &str, genre: u8, contenu: &[u8]) -> Vec<u8> {
        let mut p = index(n(nom));
        p.push(genre | 0x50);
        if genre == STRUCTURE {
            p.extend(index(n("Engine")));
        }
        p.push(contenu.len() as u8);
        p.extend(contenu);
        p
    }

    fn vrai(nom: &str) -> Vec<u8> {
        [index(n(nom)), vec![BOOLEEN | 0x80 | 0x50, 0]].concat()
    }

    /// (classe : import −1 Texture, −2 Palette, −3 harry, 0 classe ; nom ; drapeaux ; données).
    fn paquet(exports: &[(i64, &str, u32, Vec<u8>)]) -> Vec<u8> {
        let mut d = vec![0u8; 36];
        let mut table = Vec::new();
        for (classe, nom, drapeaux, donnees) in exports {
            table.extend([index(*classe), index(-1), vec![0; 4], index(n(nom))].concat());
            table.extend(drapeaux.to_le_bytes());
            table.extend(index(donnees.len() as i64));
            table.extend(index(d.len() as i64));
            d.extend(donnees);
        }
        let pos_noms = d.len();
        for nom in NOMS {
            d.extend(index(nom.len() as i64 + 1));
            d.extend(nom.bytes().chain([0; 5]));
        }
        let pos_imports = d.len();
        for (nom, dans) in [("Texture", -4i32), ("Palette", -4), ("harry", -4), ("Engine", 0)] {
            d.extend([index(0), index(0), dans.to_le_bytes().to_vec(), index(n(nom))].concat());
        }
        let pos_exports = d.len();
        d.extend(table);
        d[..4].copy_from_slice(&0x9E2A_83C1u32.to_le_bytes());
        d[4] = 129;
        let entete = [NOMS.len(), pos_noms, exports.len(), pos_exports, 4, pos_imports];
        for (i, v) in entete.into_iter().enumerate() {
            d[12 + 4 * i..16 + 4 * i].copy_from_slice(&(v as u32).to_le_bytes());
        }
        d
    }

    fn niveau(l: i32, h: i32, octets: &[u8]) -> Vec<u8> {
        [&[1, 0, 0, 0, 0][..], &index(octets.len() as i64), octets, &l.to_le_bytes(), &h.to_le_bytes()].concat()
    }

    #[test]
    fn texture_a_palette() {
        let tex = [prop("Palette", OBJET, &index(2)), vrai("bMasked"), index(0), niveau(2, 1, &[1, 0])].concat();
        let pal = [index(0), index(2), vec![1, 2, 3, 4, 5, 6, 7, 8]].concat();
        // Un homonyme sans classe Texture passe devant : il est ignoré.
        let d = paquet(&[(-1, "Tex0", 0, tex), (-2, "Pal0", 0, pal)]);
        let p = Paquet::lire(&d).unwrap();
        let t = p.texture(&d, "Tex0").unwrap().unwrap();
        assert_eq!((t.largeur, t.hauteur, t.indices, t.masquee), (2, 1, &[1u8, 0][..], true));
        assert_eq!((t.palette.len(), t.palette[1], t.palette[2]), (256, [5, 6, 7, 8], [0, 0, 0, 255]));
        assert!(p.texture(&d, "Pal0").unwrap().is_none() && p.texture(&d, "Titre").unwrap().is_none());
        assert!(p.texture_32(&d, "Tex0").unwrap().is_none());
        assert_eq!((p.paquet_de(-1), p.paquet_de(1), p.paquet_de(-99)), ("Engine", "", ""));
        assert_eq!((p.nom_objet(-2), p.nom_objet(2), p.nom_objet(0)), (Ok("Palette"), Ok("Pal0"), Ok("")));
        assert!(p.nom_objet(3).is_err() && p.nom_objet(-5).is_err() && p.nom_objet(i64::MIN).is_err());
    }

    #[test]
    fn textures_32() {
        let rouge = [0x00, 0xF8, 0, 0, 0, 0, 0, 0];
        let alpha = [&[255u8, 0, 0, 0, 0, 0, 0, 0][..], &rouge].concat();
        for (format, l, h, octets, attendu) in [
            (RGBA8, 1, 2, vec![1, 2, 3, 4, 5, 6, 7, 8], vec![1, 2, 3, 4, 5, 6, 7, 8]),
            (DXT1, 4, 4, rouge.to_vec(), [0, 0, 255, 255].repeat(16)),
            (DXT5, 4, 4, alpha, [0, 0, 255, 255].repeat(16)),
        ] {
            let vide = [prop("Format", OCTET, &[format]), index(0), vec![0]].concat();
            let tex = [prop("Format", OCTET, &[format]), index(0), niveau(l, h, &octets)].concat();
            let d = paquet(&[(-1, "Tex0", 0, vide), (-1, "Tex0", 0, tex)]);
            let p = Paquet::lire(&d).unwrap();
            assert_eq!(p.texture_32(&d, "Tex0").unwrap(), Some((l as usize, h as usize, attendu)));
            assert!(p.texture(&d, "Tex0").unwrap().is_none());
        }
    }

    #[test]
    fn valeurs_d_une_sauvegarde() {
        let element = [prop("Score", ENTIER, &7i32.to_le_bytes()), index(0)].concat();
        let liste = [index(2), element.clone(), element.clone()].concat();
        let utf16: Vec<u8> = "Été\0".encode_utf16().flat_map(u16::to_le_bytes).collect();
        let props = [
            prop("Score", REEL, &1.5f32.to_le_bytes()),
            prop("Titre", CHAINE, &[index(-4), utf16].concat()),
            prop("Titre", NOM, &index(n("Harry0"))),
            prop("Titre", CLASSE, &index(-3)),
            prop("Score", STRUCTURE, &element),
            prop("Liste", TABLEAU, &liste),
            // Un tableau d'entiers : pas des structures, il reste brut.
            prop("Liste", TABLEAU, &[1, 9, 9]),
            [index(n("Score")), vec![ENTIER | 0x20 | 0x80, 0x81, 2, 5, 0, 0, 0]].concat(),
            index(0),
        ];
        // Le cadre d'état : nœud non nul, donc une position de code en plus.
        let cadre = [index(3), index(0), vec![0; 12], index(40)].concat();
        let d = paquet(&[(-3, "Harry0", CADRE, [cadre, props.concat()].concat()), (0, "WCStarkey", 0, vec![5])]);
        let p = Paquet::lire(&d).unwrap();
        let score = || vec![("Score", 0, Valeur::Entier(7))];
        let attendu = vec![
            ("Score", 0, Valeur::Reel(1.5)),
            ("Titre", 0, Valeur::Texte("Été".into())),
            ("Titre", 0, Valeur::Texte("Harry0".into())),
            ("Titre", 0, Valeur::Texte("harry".into())),
            ("Score", 0, Valeur::Structure(score())),
            ("Liste", 0, Valeur::Tableau(vec![score(), score()])),
            ("Liste", 0, Valeur::Octets(&[1, 9, 9])),
            ("Score", 0x102, Valeur::Entier(5)),
        ];
        assert_eq!(p.valeurs_du_premier(&d, "harry").unwrap().unwrap(), attendu);
        assert!(p.valeurs_du_premier(&d, "Palette").unwrap().is_none());
        assert_eq!(p.classes(&d, "wc"), vec![("WCStarkey", &[5u8][..])]);
        assert_eq!((p.parent("WCStarkey"), p.parent("x")), (Ok("Texture"), Ok("")));
    }

    #[test]
    fn musique() {
        let morceau = |taille| [index(0), index(n("Titre")), vec![0; 4], index(taille), b"OggS".to_vec()].concat();
        let d = paquet(&[(-3, "Tex0", 0, vrai("bMasked")), (-3, "Harry0", 0, morceau(4))]);
        assert_eq!(Paquet::lire(&d).unwrap().musique(&d), Some(("titre".into(), &b"OggS"[..])));
        let negatif = [index(0), index(-1), vec![0; 4], index(4), b"OggS".to_vec()].concat();
        let d = paquet(&[(-3, "Harry0", 0, negatif)]);
        assert_eq!(Paquet::lire(&d).unwrap().musique(&d), None);
        for taille in [0, -4, 9000] {
            let d = paquet(&[(-3, "Harry0", 0, morceau(taille))]);
            assert_eq!(Paquet::lire(&d).unwrap().musique(&d), None, "{taille}");
        }
    }

    #[test]
    fn abimes() {
        let d = paquet(&[]);
        let p = Paquet::lire(&d).unwrap();
        // Une taille négative ne fait pas reculer la lecture.
        let recule = [index(n("bMasked")), vec![0x73], (-6i32).to_le_bytes().to_vec()].concat();
        assert!(p.proprietes(&recule, 0, recule.len()).is_err());
        assert!(p.proprietes(&prop("Score", ENTIER, &[1]), 0, 4).is_err());
        assert!(p.proprietes(&[1], 9, 20).is_err() && p.proprietes(&[], 0, 0).is_err());
        // Des structures plus profondes que tout ce que les jeux écrivent : la plus profonde reste brute.
        let mut b = index(0);
        for _ in 0..12 {
            b = [prop("Score", STRUCTURE, &b), index(0)].concat();
        }
        let d = paquet(&[(-3, "Harry0", 0, b)]);
        assert!(Paquet::lire(&d).unwrap().valeurs_du_premier(&d, "harry").unwrap().is_some());
        let tex = [prop("Palette", OBJET, &index(2)), index(0), niveau(2, 1, &[1, 0])].concat();
        let d = paquet(&[(-1, "Tex0", 0, tex.clone()), (-2, "Pal0", 0, vec![0, 1, 9])]);
        assert!(Paquet::lire(&d).unwrap().texture(&d[..d.len() - 1], "Tex0").is_ok());
        for coupe in 1..tex.len() {
            let d = paquet(&[(-1, "Tex0", 0, tex[..coupe].to_vec())]);
            let lue = Paquet::lire(&d).unwrap().texture(&d, "Tex0").map(|t| t.is_some());
            assert_ne!(lue, Ok(true), "coupée à {coupe}");
        }
    }
}
