//! Les joueurs de la Coupe du Monde de Quidditch : modèles `FPM1`, squelette `skl1` et banques de mouvements,
//! dans les `.ccd` des équipes (`teams/*.ccd`) et des animations (`root/Anims.ccd`).
//!
//! Format décrit dans `docs/formats/modeles_qwc.md`. En bref :
//! - `FPM1` (base b) : parties à b + u32(b+0x84), leur niveau de détail 0, ses fiches ; chaque fiche désigne un
//!   sous-maillage, une palette d'os et un matériau. Un sommet (36 octets) porte sa position DANS LE REPÈRE
//!   D'UN SEUL OS, le rang de cet os dans la palette en dernier ;
//! - `skl1` : des os de 0x58 octets, le parent désigné par sa position ;
//! - une banque : les clés, puis un répertoire de mouvements nommés ; rotations en angles x, y, z sur 16 bits,
//!   positions sur 16 bits, une image par clé.
//!
//! Tout sort dans le repère de la visionneuse (X devant, Y à gauche, Z en haut). Le jeu a X à DROITE, Y en haut, Z
//! devant : (x, y, z) du fichier → (z, −x, y), les faces changent de sens, et les rotations sortent conjuguées, comme
//! [`crate::peau`] les prend. Sans ce signe, tout est en miroir : « Nimbus 2000 » se lit à l'envers.

use crate::ccd::{self, Image};
use crate::fpm::bande;
use crate::maillages_ue::Face;
use crate::peau::{conjugue, qmul, Influence, Point, Quat};
use crate::ue::Cles;
use crate::{erreur, plus, Octets, Resultat};

const PAS_SOMMET: usize = 36;
const PAS_OS: usize = 0x58;
const PREMIER_OS: usize = 0x10;
const OS_MAX: usize = 256;
const MATERIAUX_MAX: usize = 256;
const FICHES_MAX: usize = 4096;
/// Un joueur et son balai font moins de 3 000 sommets.
const POINTS_MAX: usize = 1 << 16;
const MOUVEMENTS_MAX: usize = 64;
const BANQUE: &[u8] = &0xD9CE_785Fu32.to_le_bytes();
const ENTETE_BANQUE: usize = 0x1C;
/// Ce qui ouvre chaque table de pistes : la magie, puis la taille 8 d'une piste.
const TABLE: &[u8] = &[0x00, 0x07, 0x99, 0x86, 8, 0, 0, 0];
const TAILLE_TABLE: usize = 20;
/// Les octets laissés entre les masques d'os et les tables : 10 ou 14 dans le jeu.
const ECART_MAX: usize = 32;

/// Un modèle habillé : chaque point tient à un os et se place par le squelette.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Modele {
    /// Le nom de la texture de chaque matériau.
    pub materiaux: Vec<String>,
    pub faces: Vec<Face>,
    /// Une par point, dans l'ordre des points.
    pub influences: Vec<Influence>,
    /// Les textures des matériaux que le fichier contient, transparence comprise.
    pub textures: Vec<Image>,
}

/// Un os : son nom, et le rang de son parent (lui-même pour la racine).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Os {
    pub nom: String,
    pub parent: usize,
}

/// Un mouvement : ses pistes par rang d'os.
#[derive(Debug, Clone, PartialEq)]
pub struct Mouvement {
    pub nom: String,
    pub images: usize,
    pub cadence: f64,
    pub pistes: Vec<(usize, Cles)>,
}

fn cherche(d: &[u8], motif: &[u8], depuis: usize) -> Option<usize> {
    d.get(depuis..)?.windows(motif.len()).position(|f| f == motif).map(|p| p + depuis)
}

fn case(base: usize, pas: usize, rang: usize) -> Resultat<usize> {
    let ecart = pas.checked_mul(rang).ok_or_else(|| crate::Erreur("décalage hors du fichier".into()))?;
    plus(base, ecart)
}

/// Le `rang`-ième modèle du fichier ouvert (par [`ccd::ouvrir`]) ; None s'il en a moins.
pub fn modele(ouvert: &[u8], rang: usize) -> Resultat<Option<Modele>> {
    let mut suivants = std::iter::successors(cherche(ouvert, b"FPM1", 0), |&b| cherche(ouvert, b"FPM1", b + 4));
    let Some(base) = suivants.nth(rang) else { return Ok(None) };
    let d = Octets(ouvert);
    let nb_materiaux = d.u32(plus(base, 0x88)?)?;
    if nb_materiaux > MATERIAUX_MAX {
        return erreur("FPM1 : trop de matériaux");
    }
    let mut m = Modele::default();
    for i in 0..nb_materiaux {
        m.materiaux.push(d.chaine(plus(base, d.u32(plus(base, 0x90 + 12 * i)?)?)?)?);
    }
    let (nb_parties, parties) = (d.u32(plus(base, 0x80)?)?, plus(base, d.u32(plus(base, 0x84)?)?)?);
    let mut fiches = 0usize;
    for i in 0..nb_parties {
        let partie = case(parties, 0x30, i)?;
        let niveau = plus(base, d.u32(plus(partie, 0x24)?)?)?;
        let (nb, premiere) = (d.u32(plus(niveau, 0x20)?)?, plus(base, d.u32(plus(niveau, 0x28)?)?)?);
        // une partie vide compte aussi : la boucle reste bornée
        fiches = plus(fiches, nb.max(1))?;
        if fiches > FICHES_MAX {
            return erreur("FPM1 : trop de sous-maillages");
        }
        for k in 0..nb {
            m.sous_maillage(&d, base, case(premiere, 0x30, k)?)?;
        }
    }
    m.textures = ccd::images_nommees(ouvert, &m.materiaux)?;
    Ok(Some(m))
}

impl Modele {
    fn sous_maillage(&mut self, d: &Octets<'_>, base: usize, fiche: usize) -> Resultat<()> {
        let s = plus(base, d.u32(plus(fiche, 0x20)?)?)?;
        let palette = plus(base, d.u32(plus(fiche, 0x28)?)?)?;
        let materiau = usize::from(d.u8(plus(fiche, 0x2C)?)?);
        if materiau >= self.materiaux.len() {
            return erreur("FPM1 : matériau hors de la liste");
        }
        // Les positions du bloc comptent depuis son en-tête, dont il écrit la place.
        let indices = plus(s, plus(d.u32(plus(s, 4)?)?, 0x20)?)?
            .checked_sub(d.u32(s)?)
            .ok_or_else(|| crate::Erreur("FPM1 : indices avant le sous-maillage".into()))?;
        let nb_indices = usize::from(d.u16(plus(s, 0x12)?)?);
        let nb_sommets = usize::from(d.u16(plus(s, 0x16)?)?);
        if usize::from(d.u8(plus(s, 0x14)?)?) != PAS_SOMMET {
            return erreur("FPM1 : sommets de 36 octets attendus");
        }
        let premier = self.influences.len();
        if premier + nb_sommets > POINTS_MAX || self.faces.len() + nb_indices > POINTS_MAX * 2 {
            return erreur("FPM1 : modèle démesuré");
        }
        let nb_os = usize::from(d.u8(palette)?);
        let mut uv = Vec::with_capacity(nb_sommets);
        for k in 0..nb_sommets {
            let p = case(plus(s, 0x30)?, PAS_SOMMET, k)?;
            let rang = usize::from(d.u8(plus(p, 32)?)?);
            if rang >= nb_os {
                return erreur("FPM1 : os hors de la palette");
            }
            let os = usize::from(d.u8(plus(palette, 1 + rang)?)?);
            let [x, y, z] = [d.f32(p)?, d.f32(p + 4)?, d.f32(p + 8)?].map(f64::from);
            self.influences.push(Influence { point: premier + k, os, poids: 1.0, local: [z, -x, y] });
            uv.push([d.f32(p + 24)?, d.f32(p + 28)?].map(f64::from));
        }
        let suite = (0..nb_indices).map(|k| d.u16(case(indices, 2, k)?)).collect::<Resultat<Vec<u16>>>()?;
        for [a, b, c] in bande(&suite) {
            let t = [a, c, b].map(usize::from);
            if t.iter().any(|&i| i >= nb_sommets) {
                return erreur("FPM1 : indice hors du sous-maillage");
            }
            self.faces.push(Face { sommets: t.map(|i| premier + i), uv: t.map(|i| uv[i]), materiau });
        }
        Ok(())
    }
}

/// Le squelette de `nb` os du fichier ouvert (le jeu en a plusieurs, un par sorte de personnage) ; None s'il n'y
/// est pas.
pub fn squelette(ouvert: &[u8], nb: usize) -> Resultat<Option<Vec<Os>>> {
    if !(1..=OS_MAX).contains(&nb) {
        return erreur("skl1 : de 1 à 256 os");
    }
    let d = Octets(ouvert);
    let mut p = 0;
    while let Some(base) = cherche(ouvert, b"skl1", p) {
        if d.u32(plus(base, 4)?)? != nb {
            p = base + 4;
            continue;
        }
        let mut os = Vec::with_capacity(nb);
        for i in 0..nb {
            let o = plus(base, PREMIER_OS + PAS_OS * i)?;
            let place = d.u32(plus(o, 4)?)?;
            let parent = if place == 0 { i } else { place.wrapping_sub(PREMIER_OS) / PAS_OS };
            if parent > i || (parent == i && i > 0) {
                return erreur("skl1 : os rangé avant son parent");
            }
            os.push(Os { nom: d.chaine(plus(base, d.u32(plus(o, 0x50)?)?)?)?, parent });
        }
        return Ok(Some(os));
    }
    Ok(None)
}

/// Les mouvements demandés, dans l'ordre ; None pour ceux que le fichier n'a pas.
pub fn mouvements(ouvert: &[u8], noms: &[String]) -> Resultat<Vec<Option<Mouvement>>> {
    if noms.len() > MOUVEMENTS_MAX {
        return erreur("trop de mouvements demandés");
    }
    let d = Octets(ouvert);
    let mut lus = vec![None; noms.len()];
    let mut p = 0;
    while let Some(banque) = cherche(ouvert, BANQUE, p) {
        p = banque + BANQUE.len();
        let (Ok(taille), Ok(cles)) = (d.u32(banque + 20), d.u32(banque + 24)) else { break };
        let donnees = plus(banque, ENTETE_BANQUE)?;
        let repertoire = plus(donnees, cles)?;
        let Ok(contenu) = d.tranche(repertoire, taille) else { continue };
        for (place, nom) in lus.iter_mut().zip(noms).filter(|(l, _)| l.is_none()) {
            let mut titre = vec![1u8];
            titre.extend(nom.bytes());
            titre.push(0);
            if let Some(debut) = cherche(contenu, &titre, 0) {
                let zone = Octets(d.tranche(donnees, plus(cles, taille)?)?);
                *place = Some(mouvement(&zone, plus(cles, debut + titre.len())?, nom)?);
            }
        }
        p = plus(repertoire, taille)?;
    }
    Ok(lus)
}

/// Le mouvement décrit en `p` (après son nom) dans une banque : `d` part des clés et va au bout du répertoire.
fn mouvement(d: &Octets<'_>, p: usize, nom: &str) -> Resultat<Mouvement> {
    let (images, cadence) = (d.u32(plus(p, 4)?)?, f64::from(d.f32(plus(p, 8)?)?));
    if !(1.0..=240.0).contains(&cadence) {
        return erreur("mouvement : cadence impossible");
    }
    let mut q = plus(p, 12)?;
    for _ in 0..6 {
        // un masque d'os : nombre d'os, nombre de mots, masque du dernier mot, les mots
        let mots = d.u32(plus(q, 4)?)?;
        if mots > OS_MAX / 32 {
            return erreur("mouvement : masque d'os démesuré");
        }
        q = plus(q, 12 + 4 * mots)?;
    }
    let fin = d.0.len().min(plus(q, ECART_MAX + TABLE.len())?);
    let Some(q) = d.0.get(q..fin).and_then(|z| cherche(z, TABLE, 0)).map(|e| q + e) else {
        return erreur("mouvement : tables de pistes introuvables");
    };
    let echelles = plus(q, 2 * TAILLE_TABLE + 12)?;
    let rotations = table(d, q, f64::from(d.f32(plus(echelles, 4)?)?))?;
    let positions = table(d, plus(q, TAILLE_TABLE)?, f64::from(d.f32(plus(echelles, 12)?)?))?;
    let mut os: Vec<usize> = rotations.iter().chain(&positions).map(|c| c.os).collect();
    os.sort_unstable();
    os.dedup();
    let pistes = os
        .into_iter()
        .map(|o| {
            let de = |t: &[Courbe]| t.iter().find(|c| c.os == o).cloned().unwrap_or_default();
            (o, reunir(&de(&rotations), &de(&positions), cadence))
        })
        .collect();
    Ok(Mouvement { nom: nom.to_string(), images, cadence, pistes })
}

/// Les clés d'un os dans une table : (image, x, y, z), images croissantes.
#[derive(Debug, Clone, Default)]
struct Courbe {
    os: usize,
    cles: Vec<(u8, Point)>,
}

fn table(d: &Octets<'_>, p: usize, echelle: f64) -> Resultat<Vec<Courbe>> {
    if d.tranche(p, TABLE.len())? != TABLE {
        return erreur("mouvement : table de pistes attendue");
    }
    let (nb, os, pistes) = (d.u32(plus(p, 8)?)?, d.u32(plus(p, 12)?)?, d.u32(plus(p, 16)?)?);
    if nb > OS_MAX {
        return erreur("mouvement : trop de pistes");
    }
    let mut out = Vec::with_capacity(nb);
    for (k, &os) in d.tranche(os, nb)?.iter().enumerate() {
        let piste = case(pistes, 8, k)?;
        let (n, valeurs) = (usize::from(d.u16(plus(piste, 2)?)?), d.u32(plus(piste, 4)?)?);
        let images = d.tranche(plus(valeurs, 6 * n)?, n)?;
        if images.windows(2).any(|w| w[0] >= w[1]) {
            return erreur("mouvement : clés dans le désordre");
        }
        let cles = d
            .tranche(valeurs, 6 * n)?
            .chunks_exact(6)
            .zip(images)
            .map(|(c, &i)| (i, [0, 2, 4].map(|j| f64::from(i16::from_le_bytes([c[j], c[j + 1]])) * echelle)))
            .collect();
        out.push(Courbe { os: usize::from(os), cles });
    }
    Ok(out)
}

/// Une valeur à l'image `t`, prise ou mélangée entre ses deux clés voisines ; `defaut` sans clé.
fn valeur<T: Copy>(cles: &[(u8, T)], t: u8, defaut: T, mele: impl Fn(T, T, f64) -> T) -> T {
    let apres = cles.partition_point(|c| c.0 <= t);
    match (apres.checked_sub(1).and_then(|k| cles.get(k)), cles.get(apres)) {
        (Some(&(i, a)), Some(&(j, b))) if i < t => mele(a, b, f64::from(t - i) / f64::from(j - i)),
        (Some(&(_, a)), _) | (None, Some(&(_, a))) => a,
        (None, None) => defaut,
    }
}

/// Rotations et positions d'un os aux mêmes instants : le fichier leur donne chacune leurs clés.
fn reunir(rotations: &Courbe, positions: &Courbe, cadence: f64) -> Cles {
    let mut images: Vec<u8> = rotations.cles.iter().chain(&positions.cles).map(|c| c.0).collect();
    images.sort_unstable();
    images.dedup();
    let tours: Vec<(u8, Quat)> = rotations.cles.iter().map(|&(i, a)| (i, tour(a))).collect();
    (
        images.iter().map(|&t| valeur(&tours, t, [0.0, 0.0, 0.0, 1.0], melange)).collect(),
        images
            .iter()
            .map(|&t| {
                let [x, y, z] =
                    valeur(&positions.cles, t, [0.0; 3], |a, b, k| [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * k));
                [z, -x, y]
            })
            .collect(),
        images.iter().map(|&t| f64::from(t) / cadence).collect(),
    )
}

/// Les angles x, y, z du fichier (Z, puis Y, puis X), en rotation conjuguée du repère de la visionneuse.
fn tour([x, y, z]: Point) -> Quat {
    let axe = |k: usize, angle: f64| {
        let mut q = [0.0, 0.0, 0.0, (angle / 2.0).cos()];
        q[k] = (angle / 2.0).sin();
        q
    };
    // x, y, z du fichier sont les axes −1, 2, 0 de la visionneuse, dont la main est l'autre : les angles changent de
    // signe, donc deux fois pour x
    conjugue(qmul(qmul(axe(0, -z), axe(2, -y)), axe(1, x)))
}

fn melange(a: Quat, b: Quat, k: f64) -> Quat {
    let signe = if (0..4).map(|i| a[i] * b[i]).sum::<f64>() < 0.0 { -1.0 } else { 1.0 };
    let q = [0, 1, 2, 3].map(|i| a[i] + (signe * b[i] - a[i]) * k);
    let n = q.iter().map(|v| v * v).sum::<f64>().sqrt();
    if n > 0.0 {
        q.map(|v| v / n)
    } else {
        a
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Écrit `octets` en `p`, le tampon s'allongeant s'il le faut.
    fn pose(d: &mut Vec<u8>, p: usize, octets: &[u8]) {
        d.resize(d.len().max(p + octets.len()), 0);
        d[p..p + octets.len()].copy_from_slice(octets);
    }

    fn mots(d: &mut Vec<u8>, p: usize, valeurs: &[u32]) {
        pose(d, p, &valeurs.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>());
    }

    /// Un carré de quatre sommets : l'os 5 de la palette [9, 5] en porte trois, l'os 9 le premier.
    fn fpm() -> Vec<u8> {
        let mut d = b"FPM1".to_vec();
        mots(&mut d, 0x80, &[1, 0xA0, 1, 0x90, 0x9C]); // une partie, un matériau
        pose(&mut d, 0x9C, b"mat\0");
        mots(&mut d, 0xA0 + 0x24, &[0xD0]);
        mots(&mut d, 0xD0 + 0x20, &[1, 0, 0x100]);
        mots(&mut d, 0x100 + 0x20, &[0x140, 0, 0x130, 0]);
        pose(&mut d, 0x130, &[2, 9, 5]);
        let s = 0x140;
        mots(&mut d, s, &[0x20, 0x30 + 4 * 36]);
        pose(&mut d, s + 0x12, &[4, 0, 36, 0, 4, 0]);
        for k in 0..4u8 {
            let p = s + 0x30 + 36 * usize::from(k);
            let valeurs = [f32::from(k), 2.0, 3.0, 0.0, 0.0, 1.0, 0.25, f32::from(k) / 4.0];
            pose(&mut d, p, &valeurs.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>());
            pose(&mut d, p + 32, &[u8::from(k > 0), 0, 0, 0]);
        }
        pose(&mut d, s + 0x30 + 4 * 36, &[0, 0, 1, 0, 2, 0, 3, 0]);
        d
    }

    fn os() -> Vec<u8> {
        let mut d = b"skl1".to_vec();
        mots(&mut d, 4, &[2]);
        for (i, parent) in [0u32, 0x10].into_iter().enumerate() {
            mots(&mut d, 0x10 + 0x58 * i, &[u32::try_from(i).unwrap(), parent]);
            mots(&mut d, 0x10 + 0x58 * i + 0x50, &[0xC0 + 8 * u32::try_from(i).unwrap()]);
        }
        pose(&mut d, 0xC0, b"World\0");
        pose(&mut d, 0xC8, b"Head\0");
        d
    }

    /// L'os 1 tourne d'un quart de tour sur Z entre les images 0 et 10, et avance à l'image 5.
    fn banque() -> Vec<u8> {
        let mut cles = Vec::new();
        for v in [0i16, 0, 0, 0, 0, 6434] {
            cles.extend(v.to_le_bytes()); // π/2 × 4096
        }
        cles.extend([0, 10]);
        for v in [16384i16, 0, 8192] {
            cles.extend(v.to_le_bytes());
        }
        cles.extend([5, 1]); // l'image 5 ; puis la liste d'os (l'os 1)
        mots(&mut cles, 24, &[2 << 16, 0, 1 << 16, 14]);
        let mut rep = b"\x01groupe\0\0\x01\0\0\0\x01vole\0".to_vec();
        let p = rep.len();
        mots(&mut rep, p, &[0, 11]);
        pose(&mut rep, p + 8, &30f32.to_le_bytes());
        for i in 0..6 {
            mots(&mut rep, p + 12 + 16 * i, &[2, 1, 3, 2]);
        }
        let t = p + 12 + 96 + 10;
        for (i, piste) in [24u32, 32].into_iter().enumerate() {
            pose(&mut rep, t + 20 * i, TABLE);
            mots(&mut rep, t + 20 * i + 8, &[1, 21, piste]);
        }
        for (i, v) in [4096.0f32, 1.0 / 4096.0, 16384.0, 1.0 / 16384.0].into_iter().enumerate() {
            pose(&mut rep, t + 52 + 4 * i, &v.to_le_bytes());
        }
        let mut d = BANQUE.to_vec();
        mots(&mut d, 20, &[u32::try_from(rep.len()).unwrap(), u32::try_from(cles.len()).unwrap()]);
        d.extend(cles);
        d.extend(rep);
        d
    }

    fn proche(a: &[f64], b: &[f64]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-3)
    }

    #[test]
    fn lit_un_modele_et_ses_os() {
        let mut d = b"SHPI de tete".to_vec();
        d.extend(fpm());
        assert!(modele(&d, 1).unwrap().is_none());
        let m = modele(&d, 0).unwrap().unwrap();
        assert_eq!(m.materiaux, ["mat"]);
        assert_eq!(m.influences.iter().map(|i| i.os).collect::<Vec<_>>(), [9, 5, 5, 5]);
        assert_eq!(m.influences[1].local, [3.0, -1.0, 2.0]);
        assert_eq!(m.faces.iter().map(|f| f.sommets).collect::<Vec<_>>(), [[0, 2, 1], [1, 2, 3]]);
        assert_eq!(m.faces[0].uv[1], [0.25, 0.5]);
    }

    #[test]
    fn refuse_un_modele_abime() {
        for (place, octets) in [
            (0x130, vec![1u8]),               // l'os sort de la palette
            (0x100 + 0x2C, vec![7]),          // le matériau aussi
            (0x140 + 0x14, vec![32]),         // pas de sommet inconnu
            (0x140 + 0x30 + 4 * 36, vec![9]), // indice sans sommet
            (0x140, vec![0xFF, 0xFF]),        // indices avant le sous-maillage
            (0x80, vec![0xFF, 0xFF, 0xFF, 0xFF]),
        ] {
            let mut d = fpm();
            pose(&mut d, place, &octets);
            assert!(modele(&d, 0).is_err(), "en {place:#x}");
        }
        for fin in 4..fpm().len() {
            assert!(modele(&fpm()[..fin], 0).is_err());
        }
    }

    #[test]
    fn squelette_du_bon_nombre() {
        let lus = squelette(&os(), 2).unwrap().unwrap();
        assert_eq!(lus, [Os { nom: "World".into(), parent: 0 }, Os { nom: "Head".into(), parent: 0 }]);
        assert!(squelette(&os(), 3).unwrap().is_none());
        assert!(squelette(&os(), 0).is_err());
        let mut d = os();
        mots(&mut d, 0x10 + 0x58 + 4, &[0x10 + 0x58]);
        assert!(squelette(&d, 2).is_err());
    }

    #[test]
    fn mouvement_aux_memes_instants() {
        let lus = mouvements(&banque(), &["absent".into(), "vole".into()]).unwrap();
        assert!(lus[0].is_none());
        let m = lus[1].as_ref().unwrap();
        assert_eq!((m.images, m.cadence, m.pistes.len(), m.pistes[0].0), (11, 30.0, 1, 1));
        let (rotations, positions, temps) = &m.pistes[0].1;
        assert!(proche(temps, &[0.0, 5.0 / 30.0, 10.0 / 30.0]));
        // Z du fichier est l'axe X de la visionneuse ; un demi-quart de tour à mi-chemin, conjugué
        let demi = std::f64::consts::FRAC_PI_8;
        assert!(proche(&rotations[0], &[0.0, 0.0, 0.0, 1.0]));
        assert!(proche(&rotations[1], &[demi.sin(), 0.0, 0.0, demi.cos()]));
        assert!(proche(&positions[0], &[0.5, -1.0, 0.0]) && positions[0] == positions[2]);
    }

    #[test]
    fn refuse_un_mouvement_abime() {
        let vole = || vec!["vole".to_string()];
        let mut d = banque();
        d[ENTETE_BANQUE + 12] = 10; // deux clés à la même image
        assert!(mouvements(&d, &vole()).is_err());
        let mut d = banque();
        let t = cherche(&d, TABLE, 0).unwrap();
        d[t] = 1;
        assert!(mouvements(&d, &vole()).is_err());
        let entier = banque();
        assert!(mouvements(&entier[..entier.len() - 1], &vole()).unwrap()[0].is_none());
        assert!(mouvements(&entier, &vec![String::new(); MOUVEMENTS_MAX + 1]).is_err());
    }
}
