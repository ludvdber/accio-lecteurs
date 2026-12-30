# Parties enregistrées de HP4 à HP8 · Saved games of HP4 to HP8

Module `parties`, en lecture seule. HP1 à HP3 sont des paquets Unreal : [objets_unreal.md](objets_unreal.md). · Module `parties`, read-only. HP1 to HP3 are Unreal packages: [objets_unreal.md](objets_unreal.md).

## FR

Entiers petit-boutistes sur 4 octets, sauf mention contraire. Une **date** : année, mois, jour de la semaine, jour, heure, minute, seconde.

**HP4, `HPGOF`.** Magie `20CM`. Trois fiches de 0xAC octets à partir de 0x1C, une par emplacement :

| Position | Sens |
|---|---|
| +0x00 | niveau (texte) |
| +0x60, +0x80 | jour « 28/09/2026 », heure « 12:23:58 » |
| +0xA0 | rang ; négatif : emplacement vide |
| +0xA4 | boucliers |

Trois corps de 0x2800 octets à partir de 0x220 : des morceaux « type, taille, version, contenu », jusqu'à un type et une taille nuls. Le type 0x705 est une entité : des enregistrements « longueur (en-tête compris), attribut, valeur ». L'attribut 0x80000000 porte son nom (`GlobalData`, `MagicMastery`), 0x40000000 son type.

**HP5, `HPOOTP`.** Magie `20CM`. Trois fiches de 0x178 octets à partir de 0x20 : lieu (texte ; vide : emplacement libre), date à +0x40, chapitre à +0x6C, pourcentage à +0x70. Trois corps de 0x400 octets à partir de 0x484, qui commencent par `PTOO30.1` : points de découverte à +0x108 ; à +0x18, trois entrées « étiquette, taille, position dans le corps ». L'entrée `BOLG` (0xCC octets) est le champ de bits des drapeaux de la partie : le drapeau `n` est le bit `n`.

**HP6, `HPHBP0` à `HPHBP2`.** Magie `20CM`, date à 0x20, corps à 0x54 : `HPHB2.00WN32`, puis des entiers **gros-boutistes**. À 0x60 le nombre de sections (64 au plus), puis pour chacune sa clé, sa position depuis le corps et son nombre de paires « clé, valeur » (4 096 au plus). Une clé est l'empreinte ELF (PJW) d'un nom en minuscules.

**HP7 et HP8, `auto.sav`.** La table des noms commence à `LastSaveCheckpoint`, 8 octets après son nombre de noms (4 096 au plus). Chaque nom finit par un zéro, puis le rang du suivant (4 octets). Les valeurs se cherchent par étiquette : `S32____` (entier) ou `F32____` (réel), un zéro, le rang du nom, la valeur.

## EN

4-byte little-endian integers unless stated otherwise. A **date**: year, month, day of the week, day, hour, minute, second.

**HP4, `HPGOF`.** Magic `20CM`. Three records of 0xAC bytes from 0x1C, one per slot:

| Offset | Meaning |
|---|---|
| +0x00 | level (text) |
| +0x60, +0x80 | day "28/09/2026", time "12:23:58" |
| +0xA0 | rank; negative: empty slot |
| +0xA4 | shields |

Three bodies of 0x2800 bytes from 0x220: chunks of "type, size, version, content", up to a zero type and size. Type 0x705 is an entity: records of "length (header included), attribute, value". Attribute 0x80000000 holds its name (`GlobalData`, `MagicMastery`), 0x40000000 its type.

**HP5, `HPOOTP`.** Magic `20CM`. Three records of 0x178 bytes from 0x20: place (text; empty: free slot), date at +0x40, chapter at +0x6C, percentage at +0x70. Three bodies of 0x400 bytes from 0x484, starting with `PTOO30.1`: discovery points at +0x108; at +0x18, three entries of "tag, size, offset in the body". The `BOLG` entry (0xCC bytes) is the bit field of the game flags: flag `n` is bit `n`.

**HP6, `HPHBP0` to `HPHBP2`.** Magic `20CM`, date at 0x20, body at 0x54: `HPHB2.00WN32`, then **big-endian** integers. At 0x60 the number of sections (at most 64), then for each its key, its offset from the body and its number of "key, value" pairs (at most 4,096). A key is the ELF (PJW) hash of a lowercase name.

**HP7 and HP8, `auto.sav`.** The name table starts at `LastSaveCheckpoint`, 8 bytes after its name count (at most 4,096). Each name ends with a zero, then the rank of the next one (4 bytes). Values are found by tag: `S32____` (integer) or `F32____` (float), a zero, the rank of the name, the value.
