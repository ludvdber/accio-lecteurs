# Textes et cartes de Quidditch · Quidditch texts and cards

Module `ccd` (Coupe du Monde de Quidditch, 2003). · Module `ccd` (Quidditch World Cup, 2003).

## FR

Deux familles de fichiers `.ccd` : les textes d'une langue (`language/*.ccd`) et les illustrations des cartes (`frontend/TeamTent/VCPC*.ccd`).

**Conteneur**

| Position | Sens |
|---|---|
| 0x00 | `FKNL` |
| 0x08 | début du flux compressé (u32) |
| 0x0C | taille une fois ouvert (u32), vérifiée |

Le flux est un RefPack d'EA : un octet de drapeaux, `0xFB`, la taille ouverte en gros-boutiste (3 octets, 4 si `drapeaux & 0x84` ; précédée de la taille compressée si `drapeaux & 5 = 1`), puis les commandes. Au-delà de 32 Mio ouverts : erreur.

**Textes** : à partir de 0x18, des couples `empreinte` (u32), `position` (u32), jusqu'au premier texte. À chaque position : un u16 non lu, la longueur (u16, en unités UTF-16), puis le texte en UTF-16. Les empreintes sont les mêmes dans les onze langues.

**Illustrations** : des `SHPI` à la suite, alignés sur 16, une image chacun ; la taille du `SHPI` est à +4, son premier bloc à la position écrite à +20. Les blocs s'enchaînent (code u8, saut u24, 0 = dernier) :

| Code | Contenu |
|---|---|
| 0x7B | les pixels, un octet par pixel à +16 ; largeur et hauteur (u16) à +4 et +6 ; 1 024 au plus par côté |
| 0x2A | palette B V R A à +16 ; nombre de couleurs (u16, 256 au plus) à +4 |
| 0x24 | palette R V B à +16 ; nombre de couleurs à +4 |
| 0x70 | le nom de l'image à +4, fini par un zéro |

Les illustrations sortent en B V R A, opaques. Les textures des joueurs ([modeles_qwc.md](modeles_qwc.md)) ont la même forme et gardent leur transparence.

## EN

Two families of `.ccd` files: the texts of one language (`language/*.ccd`) and the card pictures (`frontend/TeamTent/VCPC*.ccd`).

**Container**

| Offset | Meaning |
|---|---|
| 0x00 | `FKNL` |
| 0x08 | start of the compressed stream (u32) |
| 0x0C | size once opened (u32), checked |

The stream is EA's RefPack: a flags byte, `0xFB`, the opened size in big-endian (3 bytes, 4 if `flags & 0x84`; preceded by the compressed size if `flags & 5 = 1`), then the commands. Over 32 MiB once opened: error.

**Texts**: from 0x18, pairs of `hash` (u32), `offset` (u32), up to the first text. At each offset: a u16 that is not read, the length (u16, in UTF-16 units), then the text in UTF-16. Hashes are the same in all eleven languages.

**Pictures**: consecutive `SHPI` blocks, aligned on 16, one picture each; the `SHPI` size is at +4, its first chunk at the offset written at +20. Chunks are chained (code u8, skip u24, 0 = last):

| Code | Content |
|---|---|
| 0x7B | the pixels, one byte each from +16; width and height (u16) at +4 and +6; 1,024 at most per side |
| 0x2A | B G R A palette from +16; number of colours (u16, 256 at most) at +4 |
| 0x24 | R G B palette from +16; number of colours at +4 |
| 0x70 | the picture's name from +4, zero-terminated |

Card pictures come out as B G R A, opaque. The players' textures ([modeles_qwc.md](modeles_qwc.md)) have the same shape and keep their transparency.
