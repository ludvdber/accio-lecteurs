# Images de disque · Disc images

Module `iso` (les disques de HP1 à HP7). · Module `iso` (the discs of HP1 to HP7).

## FR

- **Secteurs** : 2 048 octets dans un `.iso`. Un `.bin` ou un `.img` brut commence par `00`, dix `FF`, `00` : secteurs de 2 352 octets, données à +16, ou à +24 si l'octet 15 vaut 2 (MODE2, forme 1).
- **Descripteurs** : à partir du secteur 16, `CD001` à +1, jusqu'au genre 255. La racine vient du premier descripteur Joliet (genre 2, `%/@`, `%/C` ou `%/E` à +88 ; noms en UTF-16 gros-boutiste), sinon du descripteur primaire (genre 1). Son enregistrement est à +156.
- **Enregistrement d'un dossier** : taille (u8 ; 0 = la suite est au secteur suivant), premier secteur (u32 à +2), octets (u32 à +10), drapeaux (+25 : 0x02 dossier, 0x80 le fichier continue dans l'enregistrement suivant), longueur du nom (+32), nom (+33). Le `;1` final est retiré.

Un dossier de plus de 16 Mio, plus de 200 000 entrées ou un chemin de plus de 1 024 caractères donnent une erreur ; un dossier déjà vu n'est pas relu. Rien n'est jamais écrit.

## EN

- **Sectors**: 2,048 bytes in an `.iso`. A raw `.bin` or `.img` starts with `00`, ten `FF`, `00`: 2,352-byte sectors, data at +16, or at +24 if byte 15 is 2 (MODE2, form 1).
- **Descriptors**: from sector 16, `CD001` at +1, up to type 255. The root comes from the first Joliet descriptor (type 2, `%/@`, `%/C` or `%/E` at +88; big-endian UTF-16 names), otherwise from the primary descriptor (type 1). Its record is at +156.
- **Directory record**: size (u8; 0 = continue at the next sector), first sector (u32 at +2), bytes (u32 at +10), flags (+25: 0x02 directory, 0x80 the file continues in the next record), name length (+32), name (+33). The final `;1` is removed.

A directory over 16 MiB, more than 200,000 entries or a path over 1,024 characters give an error; a directory already seen is not read again. Nothing is ever written.
