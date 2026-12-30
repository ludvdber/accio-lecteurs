//! Les parties enregistrées de HP4 à HP8, en lecture seule : `HPGOF`, `HPOOTP`, `HPHBP0` à `HPHBP2`, `auto.sav`.
//! Formats décrits dans `docs/formats/parties.md`. Le lecteur rend ce que le jeu a écrit ; le sens de chaque compteur
//! appartient à l'appelant.

use std::collections::HashMap;

use crate::{erreur, plus, Octets, Resultat};

const MAGIE_EA: &[u8] = b"20CM";
/// Trois emplacements par fichier (HP4, HP5).
const EMPLACEMENTS: usize = 3;

/// Une date telle que le jeu l'écrit : année, mois, jour de la semaine, jour, heure, minute, seconde.
pub type DateEa = [u32; 7];

fn sous(d: &[u8], p: usize, n: usize) -> &[u8] {
    let fin = p.saturating_add(n).min(d.len());
    &d[p.min(fin)..fin]
}

fn position(d: &[u8], motif: &[u8], p: usize) -> Option<usize> {
    d.get(p..)?.windows(motif.len()).position(|f| f == motif).map(|k| p + k)
}

/// Le texte jusqu'au premier zéro ; un octet hors de l'ASCII devient U+FFFD.
fn ascii(d: &[u8]) -> String {
    d.iter().take_while(|&&b| b != 0).map(|&b| if b < 128 { char::from(b) } else { '\u{FFFD}' }).collect()
}

fn mot(d: &Octets<'_>, p: usize) -> Resultat<u32> {
    Ok(d.u32(p)? as u32)
}

fn mot_gros(d: &Octets<'_>, p: usize) -> Resultat<u32> {
    Ok(mot(d, p)?.swap_bytes())
}

fn date(d: &Octets<'_>, p: usize) -> Resultat<DateEa> {
    let mut champs = [0; 7];
    for (i, c) in champs.iter_mut().enumerate() {
        *c = mot(d, p + 4 * i)?;
    }
    Ok(champs)
}

// ── HP4 ──

const ENTETE_HP4: usize = 0x220;
const FICHE_HP4: usize = 0xAC;
const ENTITE: usize = 0x705;
const NOM_ENTITE: usize = 0x8000_0000;
const TYPE_ENTITE: usize = 0x4000_0000;

/// Un emplacement occupé, d'après l'en-tête de `HPGOF`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FicheHp4 {
    /// 1 à 3.
    pub numero: usize,
    pub nom: String,
    /// « 28/09/2026 ».
    pub jour: String,
    /// « 12:23:58 ».
    pub heure: String,
    pub rang: i32,
    pub boucliers: i32,
}

/// Les emplacements occupés de HP4 ; l'en-tête suffit.
pub fn fiches_hp4(d: &[u8]) -> Resultat<Vec<FicheHp4>> {
    if d.len() < ENTETE_HP4 || !d.starts_with(MAGIE_EA) {
        return erreur("pas une partie de HP4");
    }
    let mut fiches = Vec::new();
    for k in 0..EMPLACEMENTS {
        let base = 0x1C + k * FICHE_HP4;
        let rang = Octets(d).i32(base + 0xA0)?;
        if rang < 0 {
            continue;
        }
        let texte = |p, n| ascii(sous(d, base + p, n));
        fiches.push(FicheHp4 {
            numero: k + 1,
            nom: texte(0, 0x40),
            jour: texte(0x60, 16),
            heure: texte(0x80, 16),
            rang,
            boucliers: Octets(d).i32(base + 0xA4)?,
        });
    }
    Ok(fiches)
}

/// Une entité d'un corps de HP4 : son nom, et la valeur de chacun de ses attributs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entite<'a> {
    pub nom: String,
    pub attributs: Vec<(u32, &'a [u8])>,
}

/// Les entités du corps d'un emplacement de HP4, dans l'ordre.
pub fn entites_hp4(corps: &[u8]) -> Resultat<Vec<Entite<'_>>> {
    let o = Octets(corps);
    let (mut entites, mut p) = (Vec::new(), 0);
    while p + 12 <= corps.len() {
        let (genre, taille) = (o.u32(p)?, o.u32(p + 4)?);
        if genre == 0 && taille == 0 {
            break;
        }
        let fin = plus(p + 12, taille)?;
        let Some(bloc) = corps.get(p + 12..fin) else { return erreur("morceau hors du corps") };
        if genre == ENTITE {
            entites.push(entite(bloc)?);
        }
        p = fin;
    }
    Ok(entites)
}

fn entite(bloc: &[u8]) -> Resultat<Entite<'_>> {
    let mut lue = Entite { nom: String::new(), attributs: Vec::new() };
    let mut p = 0;
    while p + 8 <= bloc.len() {
        let (longueur, indice) = (Octets(bloc).u32(p)?, Octets(bloc).u32(p + 4)?);
        let Some(charge) = bloc.get(p + 8..plus(p, longueur)?) else { break };
        match indice {
            NOM_ENTITE => lue.nom = ascii(charge),
            TYPE_ENTITE => {}
            _ => lue.attributs.push((indice as u32, charge)),
        }
        p += longueur;
    }
    Ok(lue)
}

// ── HP5 ──

const FICHE_HP5: usize = 0x178;
const CORPS_HP5: usize = 0x484;
const TAILLE_CORPS_HP5: usize = 0x400;
const MAGIE_CORPS_HP5: &[u8] = b"PTOO30.1";
const DECOUVERTE: usize = 0x108;
const TAILLE_DRAPEAUX: usize = 0xCC;

/// Un emplacement occupé de `HPOOTP`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartieHp5<'a> {
    /// 1 à 3.
    pub numero: usize,
    pub date: DateEa,
    pub pourcentage: u32,
    pub chapitre: u32,
    /// Les points de découverte ; None sans corps reconnu.
    pub decouverte: Option<u32>,
    /// Le champ de bits des drapeaux de la partie : le drapeau `n` est le bit `n`.
    pub drapeaux: Option<&'a [u8]>,
}

/// Les emplacements de HP5 qui portent un lieu ; l'en-tête seul se lit aussi, sans les corps.
pub fn parties_hp5(d: &[u8]) -> Resultat<Vec<PartieHp5<'_>>> {
    if d.len() < 0x20 + EMPLACEMENTS * FICHE_HP5 || !d.starts_with(MAGIE_EA) {
        return erreur("pas une partie de HP5");
    }
    let o = Octets(d);
    let mut parties = Vec::new();
    for k in 0..EMPLACEMENTS {
        let base = 0x20 + k * FICHE_HP5;
        let lieu = ascii(sous(d, base, 0x40));
        if lieu.is_empty() || !lieu.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            continue;
        }
        let corps = sous(d, CORPS_HP5 + k * TAILLE_CORPS_HP5, TAILLE_CORPS_HP5);
        let lisible = corps.starts_with(MAGIE_CORPS_HP5) && corps.len() >= DECOUVERTE + 4;
        parties.push(PartieHp5 {
            numero: k + 1,
            date: date(&o, base + 0x40)?,
            pourcentage: mot(&o, base + 0x70)?,
            chapitre: mot(&o, base + 0x6C)?,
            decouverte: if lisible { Some(mot(&Octets(corps), DECOUVERTE)?) } else { None },
            drapeaux: if lisible { drapeaux(corps)? } else { None },
        });
    }
    Ok(parties)
}

/// Le morceau « GLOB » (écrit à l'envers) du corps, à la taille connue.
fn drapeaux(corps: &[u8]) -> Resultat<Option<&[u8]>> {
    for p in [0x18, 0x24, 0x30] {
        let (taille, debut) = (Octets(corps).u32(p + 4)?, Octets(corps).u32(p + 8)?);
        if &corps[p..p + 4] == b"BOLG" && taille == TAILLE_DRAPEAUX {
            if let Some(trouve) = corps.get(debut..plus(debut, taille)?) {
                return Ok(Some(trouve));
            }
        }
    }
    Ok(None)
}

// ── HP6 ──

const CORPS_HP6: usize = 0x54;
const SECTIONS_MAX: usize = 64;
const PAIRES_MAX: usize = 4096;

/// Une section d'une partie de HP6 : sa clé, puis ses paires (clé, valeur). Une clé est l'empreinte d'un nom.
pub type Section = (u32, Vec<(u32, u32)>);

/// La date et les sections d'une partie de HP6.
pub fn partie_hp6(d: &[u8]) -> Resultat<(DateEa, Vec<Section>)> {
    if d.len() < 0x130 || !d.starts_with(MAGIE_EA) || &d[CORPS_HP6..0x60] != b"HPHB2.00WN32" {
        return erreur("pas une partie de HP6");
    }
    let o = Octets(d);
    let nombre = mot_gros(&o, 0x60)? as usize;
    if !(1..=SECTIONS_MAX).contains(&nombre) || 0x64 + 12 * nombre > d.len() {
        return erreur("répertoire de sections illisible");
    }
    let mut sections = Vec::with_capacity(nombre);
    for p in (0x64..).step_by(12).take(nombre) {
        let debut = plus(CORPS_HP6, mot_gros(&o, p + 4)? as usize)?;
        let compte = mot_gros(&o, p + 8)? as usize;
        if compte > PAIRES_MAX || plus(debut, 8 * compte)? > d.len() {
            return erreur("section hors du fichier");
        }
        let paires = (debut..).step_by(8).take(compte).map(|q| Ok((mot_gros(&o, q)?, mot_gros(&o, q + 4)?)));
        sections.push((mot_gros(&o, p)?, paires.collect::<Resultat<_>>()?));
    }
    Ok((date(&o, 0x20)?, sections))
}

// ── HP7 et HP8 ──

const PREMIER_NOM: &[u8] = b"LastSaveCheckpoint";
const NOMS_MAX: i32 = 4096;
const NOM_MAX: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Nombre {
    Entier(i32),
    Reel(f32),
}

/// Chaque nom de la table d'`auto.sav`, dans l'ordre, et sa valeur (entière d'abord, 0 s'il n'en a pas).
pub fn partie_hp7(d: &[u8]) -> Resultat<Vec<(String, Nombre)>> {
    let noms = noms_hp7(d)?;
    let o = Octets(d);
    let mut valeurs: HashMap<&str, Nombre> = HashMap::new();
    for (etiquette, reel) in [(b"S32____\0", false), (b"F32____\0", true)] {
        let mut suivant = position(d, etiquette, 0);
        while let Some(p) = suivant.filter(|p| p + 16 <= d.len()) {
            if let Some(nom) = usize::try_from(o.i32(p + 8)?).ok().and_then(|i| noms.get(i)) {
                let valeur = if reel { Nombre::Reel(o.f32(p + 12)?) } else { Nombre::Entier(o.i32(p + 12)?) };
                valeurs.entry(nom).or_insert(valeur);
            }
            suivant = position(d, etiquette, p + 16);
        }
    }
    Ok(noms.iter().map(|n| (n.clone(), valeurs.get(n.as_str()).copied().unwrap_or(Nombre::Entier(0)))).collect())
}

fn noms_hp7(d: &[u8]) -> Resultat<Vec<String>> {
    let Some(mut p) = position(d, PREMIER_NOM, 0).filter(|&p| p >= 8) else {
        return erreur("pas une partie de HP7 ou HP8");
    };
    let nombre = Octets(d).i32(p - 8)?;
    if !(1..=NOMS_MAX).contains(&nombre) {
        return erreur("table de noms illisible");
    }
    let mut noms = Vec::new();
    for _ in 0..nombre {
        let reste = sous(d, p, NOM_MAX + 1);
        let Some(fin) = reste.iter().position(|&b| b == 0) else { return erreur("nom sans fin") };
        noms.push(reste[..fin].iter().map(|&b| char::from(b)).collect());
        // Le rang du nom suivant, sur 4 octets.
        p += fin + 5;
    }
    Ok(noms)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn poser(d: &mut [u8], p: usize, octets: &[u8]) {
        d[p..p + octets.len()].copy_from_slice(octets);
    }

    fn mots(valeurs: &[u32]) -> Vec<u8> {
        valeurs.iter().flat_map(|v| v.to_le_bytes()).collect()
    }

    #[test]
    fn hp4() {
        let mut d = vec![0; ENTETE_HP4];
        poser(&mut d, 0, MAGIE_EA);
        for k in [0, 2] {
            poser(&mut d, 0x1C + k * FICHE_HP4 + 0xA0, &[0xFF; 8]);
        }
        let base = 0x1C + FICHE_HP4;
        poser(&mut d, base, b"lvl_\xE9\0reste");
        poser(&mut d, base + 0x60, b"28/09/2026");
        poser(&mut d, base + 0x80, b"12:23:58");
        poser(&mut d, base + 0xA0, &mots(&[4, 31]));
        let lue = FicheHp4 {
            numero: 2,
            nom: "lvl_\u{FFFD}".into(),
            jour: "28/09/2026".into(),
            heure: "12:23:58".into(),
            rang: 4,
            boucliers: 31,
        };
        assert_eq!(fiches_hp4(&d), Ok(vec![lue]));
        assert!(fiches_hp4(&d[..ENTETE_HP4 - 1]).is_err() && fiches_hp4(&[0; 0x300]).is_err());
    }

    #[test]
    fn corps_hp4() {
        let nom = [mots(&[13, 0x8000_0000]), b"Data\0".to_vec()].concat();
        let bloc = [nom, mots(&[12, 0x4000_0000, 9, 12, 7, 42]), vec![1; 5]].concat();
        let corps =
            [mots(&[0x722, 4, 0, 5]), mots(&[ENTITE as u32, bloc.len() as u32, 0]), bloc, mots(&[0, 0, 0])].concat();
        let lues = entites_hp4(&corps).unwrap();
        assert_eq!(lues, vec![Entite { nom: "Data".into(), attributs: vec![(7, &[42, 0, 0, 0][..])] }]);
        assert!(entites_hp4(&corps[..40]).is_err() && entites_hp4(&mots(&[1, u32::MAX, 0])).is_err());
        // Un enregistrement plus court que son en-tête finit l'entité au lieu de tourner sans fin.
        assert_eq!(entites_hp4(&mots(&[ENTITE as u32, 8, 0, 0, 7])).unwrap()[0].attributs, vec![]);
    }

    #[test]
    fn hp5() {
        let mut d = vec![0; CORPS_HP5 + 2 * TAILLE_CORPS_HP5];
        poser(&mut d, 0, MAGIE_EA);
        for k in 0..2 {
            let base = 0x20 + k * FICHE_HP5;
            poser(&mut d, base, b"Hogwarts\0");
            poser(&mut d, base + 0x40, &mots(&[2026, 10, 5, 23, 22, 11, 3]));
            poser(&mut d, base + 0x6C, &mots(&[4, 14]));
        }
        poser(&mut d, 0x20 + 2 * FICHE_HP5, b"pas un lieu");
        poser(&mut d, CORPS_HP5, MAGIE_CORPS_HP5);
        poser(&mut d, CORPS_HP5 + 0x24, b"BOLG\xCC\0\0\0\0\x02\0\0");
        poser(&mut d, CORPS_HP5 + 0x200, &[0x81]);
        poser(&mut d, CORPS_HP5 + DECOUVERTE, &mots(&[330]));
        let lues = parties_hp5(&d).unwrap();
        assert_eq!(lues.iter().map(|p| p.numero).collect::<Vec<_>>(), [1, 2]);
        assert_eq!((lues[0].date, lues[0].chapitre, lues[0].pourcentage), ([2026, 10, 5, 23, 22, 11, 3], 4, 14));
        assert_eq!((lues[0].decouverte, lues[0].drapeaux.map(|g| (g.len(), g[0]))), (Some(330), Some((0xCC, 0x81))));
        assert_eq!((lues[1].decouverte, lues[1].drapeaux), (None, None));
        // L'en-tête seul.
        assert_eq!(parties_hp5(&d[..CORPS_HP5 + 4]).unwrap()[0].decouverte, None);
        poser(&mut d, CORPS_HP5 + 0x2C, &[0xFF; 4]);
        assert_eq!(parties_hp5(&d).unwrap()[0].drapeaux, None);
        assert!(parties_hp5(&d[..0x400]).is_err());
    }

    #[test]
    fn hp6() {
        let gros = |v: &[u32]| v.iter().flat_map(|v| v.to_be_bytes()).collect::<Vec<_>>();
        let mut d = vec![0; 0x130];
        poser(&mut d, 0, MAGIE_EA);
        poser(&mut d, 0x20, &mots(&[2026, 1, 2, 3, 4, 5, 6]));
        poser(&mut d, CORPS_HP6, b"HPHB2.00WN32");
        poser(&mut d, 0x60, &gros(&[2, 0xAA, 0x100 - 0x54, 2, 0xBB, 0, 0]));
        poser(&mut d, 0x100, &gros(&[1, 15, 2, 5]));
        let (date, sections) = partie_hp6(&d).unwrap();
        assert_eq!(date, [2026, 1, 2, 3, 4, 5, 6]);
        assert_eq!(sections, vec![(0xAA, vec![(1, 15), (2, 5)]), (0xBB, vec![])]);
        for (p, v) in [(0x60, 0), (0x60, 65), (0x68, u32::MAX), (0x6C, 4097), (0x6C, 40)] {
            let mut d = d.clone();
            poser(&mut d, p, &gros(&[v]));
            assert!(partie_hp6(&d).is_err(), "{p:#x} = {v}");
        }
        assert!(partie_hp6(&d[..0x12F]).is_err());
    }

    #[test]
    fn hp7() {
        let table = [&mots(&[3, 0])[..], b"LastSaveCheckpoint\0", &mots(&[1]), b"PlayerXP\0", &mots(&[2]), b"Kills\0"];
        let valeurs = [
            &b"F32____\0"[..],
            &mots(&[1, 0x3FC0_0000]),
            b"S32____\0",
            &mots(&[2, 7]),
            b"F32____\0",
            &mots(&[2, 0]),
            b"S32____\0",
            &mots(&[99, 7]),
        ];
        let d = [table.concat(), valeurs.concat()].concat();
        let attendu = [
            ("LastSaveCheckpoint".to_string(), Nombre::Entier(0)),
            ("PlayerXP".to_string(), Nombre::Reel(1.5)),
            ("Kills".to_string(), Nombre::Entier(7)),
        ];
        assert_eq!(partie_hp7(&d).unwrap(), attendu);
        for n in 0..table.concat().len() {
            assert!(partie_hp7(&d[..n]).is_err(), "coupé à {n}");
        }
        assert!(partie_hp7(&[mots(&[5000, 0]), PREMIER_NOM.to_vec(), vec![0; 9]].concat()).is_err());
    }
}
