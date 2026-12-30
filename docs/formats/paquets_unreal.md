# Paquets Unreal 1 et 2 · Unreal 1 and 2 packages

HP1 (Unreal 1, version 76) · HP2 (Unreal 1, version 79) · HP3 (Unreal 2, version 129) · sauvegardes comprises · save files included. Module `paquet_ue`.

## FR

**En-tête**

| Position | Type | Sens |
|---|---|---|
| 0x00 | u32 | signature `0x9E2A83C1` |
| 0x04 | u32 | version dans les 16 bits bas (63 au moins) |
| 0x0C | i32 | nombre de noms |
| 0x10 | i32 | position de la table des noms |
| 0x14 | i32 | nombre d'exports |
| 0x18 | i32 | position de la table des exports |
| 0x1C | i32 | nombre d'imports |
| 0x20 | i32 | position de la table des imports |

Les entiers des tables sont des **index compacts** d'Unreal (1 à 5 octets, signe dans le premier).

- **Nom** : taille (index compact, zéro final compris, 1 024 au plus), octets en latin-1, puis des drapeaux sur 4 octets.
- **Import** : paquet de la classe, classe (index de noms), objet qui le contient (i32), nom (index de noms).
- **Export** : classe, parent (références d'objets), paquet, nom, drapeaux (u32), taille des données (index compact), puis sa position (index compact), absente quand la taille vaut 0.

Une **référence d'objet** (index compact) vaut 0 pour « aucun », un nombre négatif pour l'import `−n − 1`, un positif pour l'export `n − 1`.

**Un objet** commence par ses propriétés étiquetées, terminées par le nom `None`, puis ses données propres. Dans un paquet Unreal 2, les structures et les tableaux de structures sont eux-mêmes des propriétés étiquetées, imbriquées.

Le lecteur rend les trois tables ; les noms des imports et des exports restent des indices dans la table des noms, vérifiés.

## EN

**Header**

| Offset | Type | Meaning |
|---|---|---|
| 0x00 | u32 | signature `0x9E2A83C1` |
| 0x04 | u32 | version in the low 16 bits (63 or later) |
| 0x0C | i32 | name count |
| 0x10 | i32 | name table offset |
| 0x14 | i32 | export count |
| 0x18 | i32 | export table offset |
| 0x1C | i32 | import count |
| 0x20 | i32 | import table offset |

Table integers are Unreal **compact indices** (1 to 5 bytes, sign in the first one).

- **Name**: length (compact index, trailing zero included, at most 1,024), Latin-1 bytes, then 4 bytes of flags.
- **Import**: class package, class (name indices), outer object (i32), name (name index).
- **Export**: class, parent (object references), package, name, flags (u32), data size (compact index), then its offset (compact index), absent when the size is 0.

An **object reference** (compact index) is 0 for "none", negative for import `−n − 1`, positive for export `n − 1`.

**An object** starts with its tagged properties, ended by the name `None`, then its own data. In an Unreal 2 package, structs and arrays of structs are themselves nested tagged properties.

The reader returns the three tables; import and export names stay indices into the name table, checked.
