# Textes d'EA · EA texts

HP4 (`LOCH`, `LOCL`), HP6 (`TX`). Module `textes_ea`. Les tables se cherchent dans un flux des archives BIG ([archives_ea.md](archives_ea.md)). Textes en UTF-16 petit-boutiste, terminés par un zéro. · Tables are searched for in a stream of the BIG archives ([archives_ea.md](archives_ea.md)). Texts are UTF-16 little-endian, zero-terminated.

## FR

- **HP4, table des textes** : `LOCH`, puis 0x14 octets après son début `LOCL`. Depuis `LOCL` : nombre de textes à +12 (moins de 100 000), puis à +16 la position de chaque texte, comptée depuis `LOCL`. Un flux en porte plusieurs ; le lecteur rend la plus grande.
- **HP4, clés** : octets `19 05 04 20`, nombre de paires, puis des paires « empreinte de la clé, rang du texte ». L'empreinte part de 0xFFFFFFFF : à chaque caractère, elle est multipliée par 33, puis augmentée de l'octet signé.
- **HP6** : `TX  ` et la version 1, puis pour chaque texte : empreinte de la clé (FNV-1 du nom en minuscules), taille en octets (paire, de 2 à 8 192), texte, 8 octets non lus. Une taille hors de ces bornes finit la table.

## EN

- **HP4, text table**: `LOCH`, then `LOCL` 0x14 bytes after its start. From `LOCL`: number of texts at +12 (under 100,000), then at +16 the offset of each text, counted from `LOCL`. A stream holds several; the reader returns the largest.
- **HP4, keys**: bytes `19 05 04 20`, number of pairs, then pairs of "key hash, text rank". The hash starts at 0xFFFFFFFF: for each character it is multiplied by 33, then the signed byte is added.
- **HP6**: `TX  ` and version 1, then for each text: key hash (FNV-1 of the lowercase name), size in bytes (even, 2 to 8,192), text, 8 unread bytes. A size outside these bounds ends the table.
