# Archives et flux audio d'EA · EA archives and audio streams

Modules `big` et `schl` (HP4 à HP6). · Modules `big` and `schl` (HP4 to HP6).

## FR

### Archives `BIGF` et `BIG4` (`data.big`, `movies.big`, `music.big`, `speech.big`)

| Position | Sens |
|---|---|
| 0x00 | `BIGF` ou `BIG4` |
| 0x04 | taille de l'archive (u32 petit-boutiste), non lue |
| 0x08 | nombre d'entrées (u32 **gros-boutiste**), 100 000 au plus |
| 0x0C | taille de l'en-tête, table comprise (u32 gros-boutiste) |
| 0x10 | la table : début (u32 gros-boutiste), taille (u32 gros-boutiste), nom en latin-1 fini par un zéro |

Le lecteur ne rend que la table ; une table tronquée rend les entrées qui s'y lisent en entier.

### Flux `SCHl`

Une suite de blocs : étiquette (4 octets), taille du bloc entier (u32), contenu. Un flux va de `SCHl` à `SCEl` ; entre les deux, seulement des étiquettes en `SC`. Une musique `.mus` en met plusieurs bout à bout après 256 octets d'en-tête, parfois séparés par du remplissage, qui est sauté. Dans les banques de HP6, chaque son est précédé d'un en-tête `ADAT` (sa taille à +8) et de zéros. Rien n'est décodé.

## EN

### `BIGF` and `BIG4` archives (`data.big`, `movies.big`, `music.big`, `speech.big`)

| Offset | Meaning |
|---|---|
| 0x00 | `BIGF` or `BIG4` |
| 0x04 | archive size (little-endian u32), not read |
| 0x08 | number of entries (**big-endian** u32), 100,000 at most |
| 0x0C | header size, table included (big-endian u32) |
| 0x10 | the table: offset (big-endian u32), size (big-endian u32), zero-terminated latin-1 name |

The reader returns the table only; a truncated table gives the entries that can be read whole.

### `SCHl` streams

A sequence of chunks: tag (4 bytes), size of the whole chunk (u32), content. A stream runs from `SCHl` to `SCEl`, with only `SC` tags in between. A `.mus` music file puts several end to end after a 256-byte header, sometimes separated by padding, which is skipped. In HP6 banks, each sound is preceded by an `ADAT` header (its size at +8) and zeros. Nothing is decoded.
