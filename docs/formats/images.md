# Images · Images

Modules `dxt` (HP3 à HP6), `shpi` (HP4 à HP6) et `palette` (HP1 à HP3). Tous rendent des pixels B V R A, l'ordre de `QImage.Format_ARGB32` en mémoire. · All return B G R A pixels, the in-memory order of `QImage.Format_ARGB32`.

## FR

### DXT1 et DXT5 (BC1, BC3)

Côtés multiples de 4 ; un bloc par carré de 4 × 4 pixels, ligne de blocs après ligne de blocs. Des octets au-delà du dernier bloc sont ignorés ; trop peu d'octets donne une erreur.

- **Couleurs** (8 octets, à la fin du bloc) : deux couleurs 5-6-5 (`c0`, `c1`), puis 16 indices de 2 bits, une ligne par octet, pixel de gauche dans les bits bas. Teintes 2 et 3 : `(2·c0 + c1)/3` et `(c0 + 2·c1)/3`. En DXT1 quand `c0 ≤ c1` : leur moyenne, puis un noir transparent.
- **Alpha DXT5** (8 octets, en tête du bloc) : deux alphas `a0`, `a1`, puis 16 indices de 3 bits (48 bits). Si `a0 > a1`, six alphas déduits ; sinon quatre, puis 0 et 255.
- Un canal de 5 bits devient `v << 3 | v >> 2`, un de 6 bits `v << 2 | v >> 4`.

### Blocs SHPI d'EA (HP4 à HP6)

Cherchés dans un flux quelconque. Une image DXT est décodée au niveau de mip demandé, une image à palette en entier (512 × 512 au plus) : un octet par pixel, puis sa palette B V R A, dont le nombre de couleurs est à +4 du bloc attaché `0x2A`.

| Position | Sens |
|---|---|
| 0x00 | `SHPI`, taille, nombre d'images, `G354` |
| 0x10 | par image : nom court (4 octets), position de son en-tête depuis le bloc |

- **En-tête d'image** (16 octets) : code (octet 0, bit 7 ignoré), saut vers le bloc attaché suivant (24 bits), largeur et hauteur (u16 à +4 et +6), nombre de mips (4 bits hauts de l'octet 15), puis les pixels, niveau 0 d'abord.
- **Codes** : `0x60` DXT1, `0x62` DXT5, `0x7B` image à palette.
- **Blocs attachés** : même chaînage ; `0x70` porte le nom complet de l'image, `0x2A` la palette d'une image `0x7B`.

### Images à palette d'Unreal (HP1 à HP3)

Un octet par pixel, indice dans une palette de 256 couleurs RVBA dont l'alpha ne sert pas. Un indice hors de la palette est noir et transparent ; dans une texture masquée, l'indice 0 est transparent ; tout le reste est opaque.

## EN

### DXT1 and DXT5 (BC1, BC3)

Sides are multiples of 4; one block per 4 × 4 pixel square, row of blocks after row of blocks. Bytes past the last block are ignored; too few bytes give an error.

- **Colours** (8 bytes, at the end of the block): two 5-6-5 colours (`c0`, `c1`), then 16 two-bit indices, one row per byte, leftmost pixel in the low bits. Shades 2 and 3: `(2·c0 + c1)/3` and `(c0 + 2·c1)/3`. In DXT1 when `c0 ≤ c1`: their average, then a transparent black.
- **DXT5 alpha** (8 bytes, at the start of the block): two alphas `a0`, `a1`, then 16 three-bit indices (48 bits). If `a0 > a1`, six derived alphas; otherwise four, then 0 and 255.
- A 5-bit channel becomes `v << 3 | v >> 2`, a 6-bit one `v << 2 | v >> 4`.

### EA SHPI blocks (HP4 to HP6)

Searched for in any stream. A DXT picture is decoded at the requested mip level, a palette picture in full (at most 512 × 512): one byte per pixel, then its B G R A palette, whose colour count is at +4 of the attached block `0x2A`.

| Offset | Meaning |
|---|---|
| 0x00 | `SHPI`, size, image count, `G354` |
| 0x10 | per image: short name (4 bytes), offset of its header from the block |

- **Image header** (16 bytes): code (byte 0, bit 7 ignored), jump to the next attached block (24 bits), width and height (u16 at +4 and +6), mip count (high 4 bits of byte 15), then the pixels, level 0 first.
- **Codes**: `0x60` DXT1, `0x62` DXT5, `0x7B` palette image.
- **Attached blocks**: same chaining; `0x70` holds the image's full name, `0x2A` the palette of a `0x7B` image.

### Unreal palette images (HP1 to HP3)

One byte per pixel, an index into a palette of 256 RGBA colours whose alpha is unused. An index outside the palette is transparent black; in a masked texture, index 0 is transparent; everything else is opaque.
