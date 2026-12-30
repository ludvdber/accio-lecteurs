# Banques de sons d'EA · EA sound banks

Module `banque_ea` (HP4). · Module `banque_ea` (HP4).

## FR

### Banque `BNKl` (version 5)

| Position | Sens |
|---|---|
| 0x00 | `BNKl` |
| 0x06 | nombre d'échantillons (u16) |
| 0x14 | par échantillon : position de son en-tête, comptée depuis cette case (u32) |

**En-tête d'échantillon** : `PT`, deux octets, puis des étiquettes (code u8, longueur u8, valeur gros-boutiste) jusqu'à `0xFF` ; `0xFC`, `0xFD` et `0xFE` sont seuls. `0x82` canaux (1 seul accepté), `0x84` fréquence (22 050 par défaut), `0x85` nombre d'échantillons sonores, `0x88` position des données dans la banque.

**EA-XA** : des trames de 15 octets pour 28 valeurs. Premier octet : filtre (4 bits hauts, 0 à 3), décalage (4 bits bas, plus 8). Chaque quartet `q`, signé : `s = ((q << 28 >> décalage) + c1·h1 + c2·h2) >> 8`, borné à 16 bits ; `h1` et `h2` sont les deux dernières valeurs ; `c1` = 0, 240, 460, 392 et `c2` = 0, 0, −208, −220 selon le filtre. Une trame qui commence par `0xEE` porte 30 valeurs de 16 bits gros-boutistes : `h1`, `h2`, puis 28 valeurs telles quelles.

### Table des sons

Derrière le nom de la banque entouré de zéros : une fiche de 24 octets par son (hachage FNV-1 de son nom, 12 octets fixes, son rang, 4 octets), puis un nœud par rang (40 octets, dont le nombre d'échantillons à +32, puis 16 octets par échantillon : son numéro d'abord).

## EN

### `BNKl` bank (version 5)

| Offset | Meaning |
|---|---|
| 0x00 | `BNKl` |
| 0x06 | number of samples (u16) |
| 0x14 | per sample: offset of its header, counted from this very cell (u32) |

**Sample header**: `PT`, two bytes, then tags (code u8, length u8, big-endian value) up to `0xFF`; `0xFC`, `0xFD` and `0xFE` stand alone. `0x82` channels (only 1 accepted), `0x84` sample rate (22,050 by default), `0x85` number of sound samples, `0x88` offset of the data in the bank.

**EA-XA**: 15-byte frames for 28 values. First byte: filter (high 4 bits, 0 to 3), shift (low 4 bits, plus 8). For each signed nibble `q`: `s = ((q << 28 >> shift) + c1·h1 + c2·h2) >> 8`, clamped to 16 bits; `h1` and `h2` are the last two values; `c1` = 0, 240, 460, 392 and `c2` = 0, 0, −208, −220 depending on the filter. A frame starting with `0xEE` holds 30 big-endian 16-bit values: `h1`, `h2`, then 28 values as they are.

### Sound table

After the bank name surrounded by zeros: one 24-byte record per sound (FNV-1 hash of its name, 12 fixed bytes, its rank, 4 bytes), then one node per rank (40 bytes, with the number of samples at +32, then 16 bytes per sample, its number first).
