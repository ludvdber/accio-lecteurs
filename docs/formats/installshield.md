# Cabinets InstallShield · InstallShield cabinets

Module `installshield` (les CD de HP1 et HP2, 2001-2002). · Module `installshield` (the HP1 and HP2 CDs, 2001-2002).

Disposition connue par le projet libre [unshield](https://github.com/twogood/unshield) (MIT), relevée sur ces deux jeux. · Layout known from the free project [unshield](https://github.com/twogood/unshield) (MIT), checked on these two games.

## FR

- **En-tête commun** (`data1.hdr` et chaque `dataN.cab`) : `ISc(`, version (u32 à +4), position du descripteur (u32 à +12). Version majeure : si l'octet haut vaut 1, bits 12 à 15 ; s'il vaut 2 ou 4, les 16 bits bas divisés par 100. Seules les versions 6 et suivantes sont lues.
- **Descripteur** : à +0x0C, position de la table (relative au descripteur) ; à +0x1C, nombre de dossiers ; à +0x28, nombre de fichiers ; à +0x2C, position des fichiers dans la table. La table commence par la position du nom de chaque dossier. Noms en Windows-1252, terminés par un zéro.
- **Fichier** (0x57 octets) : drapeaux (u16 : 1 scindé, 2 brouillé, 4 compressé, 8 invalide), taille (u64 à +2), taille stockée (u64 à +10), position (u64 à +18), MD5 (+26), nom (u32 à +0x3A), dossier (u16 à +0x3E), fichier précédent (u32 à +0x4C) et drapeaux de lien (+0x54 : 1 = même contenu que le précédent), volume (u16 à +0x55).
- **Listes** : à +0x3E du descripteur, 71 listes chaînées de groupes de fichiers, puis 71 de composants. Un maillon : nom, descripteur, maillon suivant (u32). Un groupe : nom, puis premier et dernier fichier à +0x16 et +0x1A. Un composant : nom, puis à +0x1C le dossier d'où venaient les fichiers.
- **Volume** : après l'en-tête commun, premier et dernier fichier (u32 à +8 et +12), puis position et taille stockée de la part du premier (u64 à +16 et +32) et du dernier (+40 et +56). Un fichier scindé finit un volume et continue au début du suivant.
- **Contenu compressé** : suite de blocs « longueur (u16), flux deflate brut », avec ou sans bloc final.

Un fichier brouillé n'est pas lu. Plus de 50 000 fichiers, un lien qui boucle ou un contenu plus long qu'annoncé donnent une erreur. Rien n'est jamais écrit.

## EN

- **Common header** (`data1.hdr` and every `dataN.cab`): `ISc(`, version (u32 at +4), descriptor offset (u32 at +12). Major version: if the high byte is 1, bits 12 to 15; if it is 2 or 4, the low 16 bits divided by 100. Only versions 6 and later are read.
- **Descriptor**: at +0x0C, table offset (from the descriptor); at +0x1C, number of directories; at +0x28, number of files; at +0x2C, offset of the files in the table. The table starts with the offset of each directory name. Names are Windows-1252, zero-terminated.
- **File** (0x57 bytes): flags (u16: 1 split, 2 obfuscated, 4 compressed, 8 invalid), size (u64 at +2), stored size (u64 at +10), offset (u64 at +18), MD5 (+26), name (u32 at +0x3A), directory (u16 at +0x3E), previous file (u32 at +0x4C) and link flags (+0x54: 1 = same content as the previous one), volume (u16 at +0x55).
- **Lists**: at +0x3E of the descriptor, 71 linked lists of file groups, then 71 of components. A link: name, descriptor, next link (u32). A group: name, then first and last file at +0x16 and +0x1A. A component: name, then at +0x1C the directory the files came from.
- **Volume**: after the common header, first and last file (u32 at +8 and +12), then offset and stored size of the first file's part (u64 at +16 and +32) and of the last one's (+40 and +56). A split file ends one volume and continues at the start of the next.
- **Compressed content**: a series of blocks, "length (u16), raw deflate stream", with or without a final block.

An obfuscated file is not read. More than 50,000 files, a looping link or content longer than announced give an error. Nothing is ever written.
