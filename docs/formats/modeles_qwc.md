# Joueurs de Quidditch · Quidditch players

Module `modeles_qwc` (Coupe du Monde de Quidditch, 2003). · Module `modeles_qwc` (Quidditch World Cup, 2003).

## FR

Les équipes sont dans `teams/*.ccd`, un modèle par joueur, balai compris : batteur 1, batteur 2, poursuiveurs 1 à 3, gardien, attrapeur. Le squelette et les mouvements communs sont dans `root/Anims.ccd`. Le conteneur est celui de [ccd.md](ccd.md) ; une fois ouvert, le fichier est une suite de blocs `SHPI` (les textures), `FPM1` (les modèles), `skl1` (les squelettes) et de banques de mouvements.

Toutes les valeurs sont en petit-boutiste. Le jeu a X à droite, Y en haut et regarde +Z ; le lecteur rend X devant, Y à gauche, Z en haut : (x, y, z) → (z, −x, y). Le repère change de main, donc les faces changent de sens.

**`FPM1`** (positions comptées depuis le début du bloc)

| Position | Sens |
|---|---|
| 0x80, 0x84 | nombre de parties, position de la première (0x30 octets chacune) |
| 0x88 | nombre de matériaux ; ils suivent à 0x90, 12 octets chacun, le premier u32 = position du nom de la texture |

- partie : +0x24 position de son niveau de détail 0 ;
- niveau : +0x20 nombre de fiches, +0x28 position de la première (0x30 octets chacune) ;
- fiche : +0x20 position du sous-maillage, +0x28 position de la palette d'os (un octet de compte, puis les rangs d'os), +0x2C matériau (u8).

Sous-maillage, au début s : h = u32(s), i = u32(s + 4), les indices sont à s + i − h + 0x20 (u16, une bande de triangles, les dégénérés s'écartent) ; +0x12 nombre d'indices (u16), +0x14 taille d'un sommet (u8, toujours 36), +0x16 nombre de sommets (u16), sommets dès +0x30 : position (3 × f32), normale (3 × f32), UV (2 × f32), puis 4 octets dont le premier est le rang de l'os DANS LA PALETTE. Un sommet ne tient qu'à un os et sa position est écrite dans le repère de cet os : sans squelette posé, le modèle est en morceaux.

**`skl1`** : +4 nombre d'os, puis des os de 0x58 octets dès +0x10 : rang, position du parent (0 = racine), du premier enfant, du frère, matrice 4 × 4 (toujours l'identité), position du nom à +0x50. Les joueurs ont 39 os.

**Banque de mouvements** : magie 0xD9CE785F, en-tête de 0x1C octets (+20 taille du répertoire, +24 taille des clés), les clés, puis le répertoire. Chaque mouvement du répertoire : l'octet 1, son nom fini par un zéro, un u32 nul, le nombre d'images (u32), la cadence (f32), six masques d'os (nombre d'os, nombre de mots, masque du dernier mot, les mots), 10 ou 14 octets, puis deux tables de pistes, les rotations et les positions :

| Position | Sens |
|---|---|
| +0 | 0x86990700 |
| +4 | 8, la taille d'une piste |
| +8 | nombre de pistes |
| +12 | position des rangs d'os (un octet chacun), dans les clés |
| +16 | position des pistes : u16, nombre de clés (u16), position des clés (u32) |

Douze octets après les tables, les échelles (f32) : celle des rotations et son inverse, celle des positions et son inverse. Une piste écrit ses clés à la suite (3 × i16), puis l'image de chacune (un octet). Une rotation est faite de trois angles en radians, appliqués X, puis Y, puis Z. Rotations et positions n'ont pas les mêmes instants : le lecteur les réunit, mélangées entre deux clés.

**Pas encore lu** : les cinématiques `csstream/*.sfa`, les niveaux de détail suivants, les événements des mouvements.

## EN

Teams are in `teams/*.ccd`, one model per player, broom included: beater 1, beater 2, chasers 1 to 3, keeper, seeker. The shared skeleton and movements are in `root/Anims.ccd`. The container is the one in [ccd.md](ccd.md); once opened, the file is a run of `SHPI` (textures), `FPM1` (models), `skl1` (skeletons) and movement banks.

All values are little-endian. The game has X to the right, Y up and looks towards +Z; the reader returns X forward, Y left, Z up: (x, y, z) → (z, −x, y). Handedness changes, so faces are wound the other way.

**`FPM1`** (offsets from the start of the block)

| Offset | Meaning |
|---|---|
| 0x80, 0x84 | number of parts, offset of the first (0x30 bytes each) |
| 0x88 | number of materials; they follow at 0x90, 12 bytes each, the first u32 = offset of the texture's name |

- part: +0x24 offset of its level of detail 0;
- level: +0x20 number of records, +0x28 offset of the first (0x30 bytes each);
- record: +0x20 offset of the submesh, +0x28 offset of the bone palette (a count byte, then bone indices), +0x2C material (u8).

Submesh, starting at s: h = u32(s), i = u32(s + 4), indices are at s + i − h + 0x20 (u16, a triangle strip, degenerate triangles are dropped); +0x12 number of indices (u16), +0x14 vertex size (u8, always 36), +0x16 number of vertices (u16), vertices from +0x30: position (3 × f32), normal (3 × f32), UV (2 × f32), then 4 bytes, the first being the bone's index IN THE PALETTE. A vertex belongs to a single bone and its position is written in that bone's space: without a posed skeleton, the model is in pieces.

**`skl1`**: +4 number of bones, then 0x58-byte bones from +0x10: index, offset of the parent (0 = root), of the first child, of the sibling, 4 × 4 matrix (always the identity), offset of the name at +0x50. Players have 39 bones.

**Movement bank**: magic 0xD9CE785F, 0x1C-byte header (+20 size of the directory, +24 size of the keys), the keys, then the directory. Each movement in the directory: byte 1, its zero-terminated name, a zero u32, the number of frames (u32), the rate (f32), six bone masks (number of bones, number of words, mask of the last word, the words), 10 or 14 bytes, then two track tables, rotations and positions:

| Offset | Meaning |
|---|---|
| +0 | 0x86990700 |
| +4 | 8, the size of a track |
| +8 | number of tracks |
| +12 | offset of the bone indices (one byte each), within the keys |
| +16 | offset of the tracks: u16, number of keys (u16), offset of the keys (u32) |

Twelve bytes after the tables come the scales (f32): the rotations' and its inverse, the positions' and its inverse. A track writes its keys in a row (3 × i16), then the frame of each one (one byte). A rotation is three angles in radians, applied X, then Y, then Z. Rotations and positions do not share their frames: the reader merges them, blending between two keys.

**Not read yet**: the `csstream/*.sfa` cutscenes, the other levels of detail, the movements' events.
