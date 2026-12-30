# Modèles FPM d'EA · EA FPM models

HP5, HP6 (FPM4, FPM8). Module `fpm`. Le lecteur rend le niveau de détail 0 (le plus fin) de chaque partie : points, triangles, coordonnées de texture et texture de chaque triangle. · The reader returns level of detail 0 (the finest) of each part: points, triangles, texture coordinates and the texture of each triangle.

## FR

**Où les trouver.** Dans les [flux STRM](strm.md) des archives BIGF (`data2.big` de HP5, `data3.big` de HP6) : `events/body_models/body_<nom>.str.shd` pour le corps, `heads/head_models/head_<nom>.str.shd` pour la tête des élèves. Le `.shd` porte la version haute, le `.ffs` la basse. Un asset de type `0x6B43` est le FPM ; ses textures sont des blocs SHPI du même flux ([images.md](images.md)).

`F` est le début du FPM ; toutes les positions sont des u32 comptés depuis `F`, sauf mention contraire.

| Position | Sens |
|---|---|
| F+0x00 | `FPM4` ou `FPM8` |
| F+0x0C | base des indices |
| F+0x80, F+0x84 | nombre de parties, position de leur table (0x30 octets par partie) |
| F+0x88, F+0x8C | nombre de matériaux, position de leur table (16 octets par matériau) |
| F+0x90, F+0x94 | nombre de textures, position de leur table (une position de nom par texture, nom terminé par un zéro) |

- **Partie** : `+0x20` nombre de niveaux de détail (0 : partie vide), `+0x24` position du niveau 0.
- **Niveau de détail** : `+0x20` nombre de fiches, `+0x28` position de leur table (0x30 octets par fiche).
- **Fiche** : `+0x20` position du sous-maillage, `+0x2C` matériau (u8).
- **Matériau** : u32, position d'une fiche dont le u16 de tête est l'indice de la texture.
- **Sous-maillage** (`S`, commence par `PH`) :

| Position | Type | Sens |
|---|---|---|
| S+0x02 | u16 | nombre d'indices |
| S+0x14 | u32 | position des indices, depuis `F + base des indices` |
| S+0x24 | u8 | pas d'un sommet (32 au moins) |
| S+0x25 | u8 | bit 0x80 : disposition haute |
| S+0x26 | u16 | nombre de sommets |
| S+0x40 | | les sommets |

- **Sommet** : position en trois f32 au début ; coordonnées de texture en deux f32, à `pas − 8` en disposition haute, sinon à 24.
- **Indices** : des u16 en bande de triangles ; un triangle dégénéré s'écarte, et un sur deux est retourné.
- **Repère** : Y en haut, le modèle regarde +Z. Le lecteur rend `(z, x, y)` : X devant, Y à gauche, Z en haut.

Les mouvements sont dans des banques CCT (`.rcb` + `.bnk`), que ce dépôt ne lit pas encore.

## EN

**Where they live.** In the [STRM streams](strm.md) of the BIGF archives (`data2.big` in HP5, `data3.big` in HP6): `events/body_models/body_<name>.str.shd` for the body, `heads/head_models/head_<name>.str.shd` for the students' heads. `.shd` holds the high version, `.ffs` the low one. An asset of type `0x6B43` is the FPM; its textures are SHPI blocks in the same stream ([images.md](images.md)).

`F` is the start of the FPM; every offset is a u32 counted from `F` unless stated otherwise.

| Offset | Meaning |
|---|---|
| F+0x00 | `FPM4` or `FPM8` |
| F+0x0C | index base |
| F+0x80, F+0x84 | part count, offset of their table (0x30 bytes per part) |
| F+0x88, F+0x8C | material count, offset of their table (16 bytes per material) |
| F+0x90, F+0x94 | texture count, offset of their table (one name offset per texture, zero-terminated name) |

- **Part**: `+0x20` level-of-detail count (0: empty part), `+0x24` offset of level 0.
- **Level of detail**: `+0x20` entry count, `+0x28` offset of their table (0x30 bytes per entry).
- **Entry**: `+0x20` sub-mesh offset, `+0x2C` material (u8).
- **Material**: u32, offset of an entry whose leading u16 is the texture index.
- **Sub-mesh** (`S`, starts with `PH`):

| Offset | Type | Meaning |
|---|---|---|
| S+0x02 | u16 | index count |
| S+0x14 | u32 | index offset, from `F + index base` |
| S+0x24 | u8 | vertex stride (at least 32) |
| S+0x25 | u8 | bit 0x80: high layout |
| S+0x26 | u16 | vertex count |
| S+0x40 | | the vertices |

- **Vertex**: position as three f32 at the start; texture coordinates as two f32, at `stride − 8` in the high layout, otherwise at 24.
- **Indices**: u16 in a triangle strip; degenerate triangles are dropped, and every other one is flipped.
- **Axes**: Y up, the model faces +Z. The reader returns `(z, x, y)`: X forward, Y left, Z up.

Animations are in CCT banks (`.rcb` + `.bnk`), which this repository does not read yet.
