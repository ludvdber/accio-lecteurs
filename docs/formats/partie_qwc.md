# Partie de Quidditch · Quidditch save

Module `partie_qwc` (Coupe du Monde de Quidditch, 2003). · Module `partie_qwc` (Quidditch World Cup, 2003).

## FR

Le fichier est `Documents/EA Games Saves/Harry Potter - <titre>/Harry Potter - <titre>`, un par langue jouée ; il fait 15 908 octets. Lecture seule : rien n'y est jamais écrit.

| Position | Sens |
|---|---|
| 0x00 | en-tête de 0x1C octets, non lu |
| 0x1C | entrées, l'une après l'autre, jusqu'à une clé nulle ; le reste du fichier est une réserve d'entrées vides |

**Entrée** : `clé` (u32), `genre` (u32 : 0 octet, 1 u16, 2 et 6 u32, 8 flottant, 9 fiches), `nombre` (u16), `taille` (u16), puis `nombre × taille` octets de valeurs, complétés pour finir sur un multiple de 4. Les clés sont des empreintes dont le jeu a perdu les noms ; seules celles-ci ont un sens établi :

| Clé | Valeurs | Sens |
|---|---|---|
| `acfe6233` | 15 × u16 | cartes possédées : le bit `r` du mot `g` pour la carte `r` du groupe `g` ; 10 cartes dans les groupes 0 à 3, 4 dans le groupe 4, 6 dans les groupes 5 à 14, soit 104 |
| `a20daf5d` | u32 | nombre de cartes gagnées (écran « Statut » du Vestiaire) |
| `a4bebcdd` | u32 | records battus |
| `f82cee20` | 4 × 316 octets | une fiche par maison : son rang à +4 (0 = Gryffondor), puis six défis de 0x1C octets à partir de +0x20 : état (u32), temps du joueur (flottant, en secondes), un mot vide, les trois temps à battre (flottants, +12, +16, +20) |

Une entrée qui déborde du fichier, ou un fichier de plus de 1 Mio, donne une erreur.

## EN

The file is `Documents/EA Games Saves/Harry Potter - <title>/Harry Potter - <title>`, one per language played; it is 15,908 bytes long. Read only: nothing is ever written to it.

| Offset | Meaning |
|---|---|
| 0x00 | 0x1C-byte header, not read |
| 0x1C | entries, one after the other, up to a null key; the rest of the file is a reserve of empty entries |

**Entry**: `key` (u32), `kind` (u32: 0 byte, 1 u16, 2 and 6 u32, 8 float, 9 records), `count` (u16), `size` (u16), then `count × size` bytes of values, padded to end on a multiple of 4. Keys are hashes whose names the game has lost; only these have an established meaning:

| Key | Values | Meaning |
|---|---|---|
| `acfe6233` | 15 × u16 | cards owned: bit `r` of word `g` for card `r` of group `g`; 10 cards in groups 0 to 3, 4 in group 4, 6 in groups 5 to 14, 104 in all |
| `a20daf5d` | u32 | number of cards won ("Status" screen of the Locker Room) |
| `a4bebcdd` | u32 | records beaten |
| `f82cee20` | 4 × 316 bytes | one record per house: its rank at +4 (0 = Gryffindor), then six 0x1C-byte challenges from +0x20: state (u32), player's time (float, seconds), an empty word, the three times to beat (floats, +12, +16, +20) |

An entry that runs past the end of the file, or a file over 1 MiB, gives an error.
