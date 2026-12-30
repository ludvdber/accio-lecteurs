//! Les banques de sons « BNKl » d'EA et leur codage EA-XA (les sons des cartes de HP4), et la table qui relie le nom
//! d'un son à ses échantillons. Format décrit dans `docs/formats/banques_ea.md`.

use crate::{erreur, Octets, Resultat};

const COEFS: [i64; 8] = [0, 240, 460, 392, 0, 0, -208, -220];
const TRAME_PCM: u8 = 0xEE;
/// Les octets 4 à 15 de chaque fiche de la table, les mêmes pour tous les sons.
const SIGNATURE: [u8; 12] = [0x01, 0, 0, 0, 0xD0, 0x07, 0, 0, 0x5C, 0x83, 0x76, 0x04];

/// L'échantillon `numero` (à partir de 1) d'une banque : (fréquence, PCM 16 bits mono).
pub fn echantillon(banque: &[u8], numero: usize) -> Resultat<(u32, Vec<i16>)> {
    let o = Octets(banque);
    if !banque.starts_with(b"BNKl") {
        return erreur("BNKl attendu au début du fichier");
    }
    if numero == 0 || numero > usize::from(o.u16(6)?) {
        return erreur("échantillon absent de la banque");
    }
    let entree = 0x14 + 4 * (numero - 1);
    let p = entree + o.u32(entree)?;
    if banque.get(p..p + 2) != Some(b"PT") {
        return erreur("PT attendu en tête de l'échantillon");
    }
    let (mut canaux, mut frequence, mut total, mut debut) = (1, 22_050, None, None);
    let mut q = p + 4;
    // Un en-tête tronqué rend ce qu'il porte : seuls le nombre et la place des échantillons sont obligatoires.
    while let Some(&t) = banque.get(q) {
        q += 1;
        match t {
            0xFF => break,
            0xFC..=0xFE => continue,
            _ => {}
        }
        let Some(&n) = banque.get(q) else { break };
        let fin = banque.len().min(q + 1 + usize::from(n));
        let v = banque[q + 1..fin].iter().fold(0usize, |v, &b| v.saturating_mul(256).saturating_add(usize::from(b)));
        q += 1 + usize::from(n);
        match t {
            0x82 => canaux = v,
            0x84 => frequence = v,
            0x85 => total = Some(v),
            0x88 => debut = Some(v),
            _ => {}
        }
    }
    let (Some(total), Some(debut)) = (total, debut) else {
        return erreur("en-tête d'échantillon incomplet");
    };
    if canaux != 1 {
        return erreur("échantillon qui n'est pas mono");
    }
    let frequence = u32::try_from(frequence).or_else(|_| erreur("fréquence démesurée"))?;
    Ok((frequence, decoder_ea_xa(banque, debut, total)))
}

/// EA-XA v2 mono vers PCM 16 bits : trames de 15 octets pour 28 échantillons, ou `0xEE`, deux échantillons d'amorce et
/// 28 échantillons gros-boutistes. S'arrête où les données manquent.
pub fn decoder_ea_xa(donnees: &[u8], debut: usize, total: usize) -> Vec<i16> {
    let mut out = Vec::new();
    let (mut h1, mut h2) = (0i64, 0i64);
    let mut reste = donnees.get(debut..).unwrap_or_default();
    while out.len() < total {
        let Some(&info) = reste.first() else { break };
        if info == TRAME_PCM {
            let Some((trame, suite)) = reste.split_at_checked(61) else { break };
            let mots: Vec<i16> = trame[1..].chunks_exact(2).map(|c| i16::from_be_bytes([c[0], c[1]])).collect();
            (h1, h2) = (i64::from(mots[0]), i64::from(mots[1]));
            out.extend_from_slice(&mots[2..]);
            reste = suite;
            continue;
        }
        let filtre = usize::from(info >> 4);
        let Some((trame, suite)) = reste.split_at_checked(15).filter(|_| filtre <= 3) else { break };
        let decalage = (info & 0x0F) + 8;
        for i in 0..28 {
            let octet = trame[1 + i / 2];
            let quartet = i64::from(if i % 2 == 1 { octet & 0x0F } else { octet >> 4 });
            let s = (((((quartet ^ 8) - 8) << 28) >> decalage) + COEFS[filtre] * h1 + COEFS[filtre + 4] * h2) >> 8;
            let s = s.clamp(-32_768, 32_767);
            (h2, h1) = (h1, s);
            out.push(s as i16);
        }
        reste = suite;
    }
    out.truncate(total);
    out
}

/// Pour une table : le hachage FNV-1 d'un son, puis les numéros de ses échantillons.
pub type Sons = Vec<(u32, Vec<u32>)>;

/// La table des sons de la banque `nom` dans un flux de HP4 : des fiches de 24 octets, puis un nœud par rang. Vide si
/// la banque n'y est pas ou si sa table est incomplète.
pub fn table_sons(flux: &[u8], nom: &str) -> Sons {
    lire_table(flux, nom).unwrap_or_default()
}

fn trouver(d: &[u8], motif: &[u8], depuis: usize) -> Option<usize> {
    d.get(depuis..)?.windows(motif.len()).position(|f| f == motif).map(|k| depuis + k)
}

fn lire_table(flux: &[u8], nom: &str) -> Option<Sons> {
    let o = Octets(flux);
    let marque = [b"\0", nom.as_bytes(), b"\0\0\0\0\0"].concat();
    // Le flux porte les tables d'autres banques, de même signature : partir du nom de celle-ci.
    let mut p = trouver(flux, &SIGNATURE, trouver(flux, &marque, 0)?)?.checked_sub(4)?;
    let mut fiches = Vec::new();
    while p + 24 <= flux.len() && flux[p + 4..p + 16] == SIGNATURE {
        fiches.push((o.u32(p).ok()? as u32, o.u32(p + 16).ok()?));
        p += 24;
    }
    let mut noeuds: Vec<Vec<u32>> = Vec::with_capacity(fiches.len());
    for _ in 0..fiches.len() {
        flux.get(p..p + 40)?;
        let n = usize::from(o.u16(p + 32).ok()?);
        flux.get(p..p + 40 + 16 * n)?;
        noeuds.push((0..n).filter_map(|k| o.u32(p + 40 + 16 * k).ok().map(|v| v as u32)).collect());
        p += 40 + 16 * n;
    }
    // Un rang répété ne recopie pas mille fois un grand nœud : chacun ne sert qu'une fois dans une vraie table.
    Some(fiches.into_iter().filter_map(|(h, rang)| Some((h, std::mem::take(noeuds.get_mut(rang)?)))).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn banque(etiquettes: &[u8], donnees: &[u8]) -> Vec<u8> {
        let mut d = b"BNKl\x05\0\x01\0".to_vec();
        d.resize(0x14, 0);
        d.extend(4u32.to_le_bytes());
        d.extend(b"PT\0\0");
        d.extend(etiquettes);
        d.resize(0x40, 0);
        d.extend(donnees);
        d
    }

    #[test]
    fn trames_codees_et_pcm() {
        // filtre 0, décalage 8 + 4 : un quartet q vaut (q << 28 >> 12) >> 8 = q << 8.
        let mut trames = vec![0x04, 0x1F];
        trames.extend([0u8; 13]);
        trames.push(TRAME_PCM);
        for v in 0..30i16 {
            trames.extend((v * 100).to_be_bytes());
        }
        let d = banque(&[0xFD, 0x84, 2, 0x56, 0x22, 0x85, 1, 40, 0x88, 1, 0x40, 0xFF], &trames);
        let (f, pcm) = echantillon(&d, 1).unwrap();
        assert_eq!((f, pcm.len()), (22_050, 40));
        assert_eq!(&pcm[..3], &[256, -256, 0]);
        assert_eq!(&pcm[28..31], &[200, 300, 400]);
    }

    #[test]
    fn banque_abimee() {
        let d = banque(&[0x85, 1, 40, 0x88, 1, 0x40, 0xFF], &[]);
        assert_eq!(echantillon(&d, 1).unwrap().1, vec![]);
        assert!(echantillon(&d, 0).is_err() && echantillon(&d, 2).is_err());
        assert!(echantillon(&d[..0x1C], 1).is_err());
        assert!(echantillon(&banque(&[0x82, 1, 2, 0x85, 1, 1, 0x88, 1, 1, 0xFF], &[]), 1).is_err());
        assert!(echantillon(b"BNKl", 1).is_err() && echantillon(b"", 1).is_err());
        assert!(decoder_ea_xa(&[0x40; 15], 0, 28).is_empty());
    }

    #[test]
    fn table() {
        let mut d = b"xx\0fe_cards\0\0\0\0\0zz".to_vec();
        for (h, rang) in [(7u32, 1u32), (9, 0)] {
            d.extend(h.to_le_bytes());
            d.extend(SIGNATURE);
            d.extend(rang.to_le_bytes());
            d.extend([0u8; 4]);
        }
        for numeros in [&[5u32][..], &[2, 3]] {
            let mut n = [0u8; 40];
            n[32] = numeros.len() as u8;
            d.extend(n);
            for v in numeros {
                d.extend(v.to_le_bytes());
                d.extend([0u8; 12]);
            }
        }
        assert_eq!(table_sons(&d, "fe_cards"), vec![(7, vec![2, 3]), (9, vec![5])]);
        assert!(table_sons(&d[..d.len() - 1], "fe_cards").is_empty());
        assert!(table_sons(&d, "fe_general").is_empty());
    }
}
