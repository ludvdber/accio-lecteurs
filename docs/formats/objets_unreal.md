# Objets d'un paquet Unreal · Objects of an Unreal package

HP1 et HP2 (Unreal 1), HP3 (Unreal 2), sauvegardes comprises · save files included. Module `objets_ue`. Les tables du paquet : [paquets_unreal.md](paquets_unreal.md) · The package tables: [paquets_unreal.md](paquets_unreal.md).

## FR

**Cadre d'état.** Quand les drapeaux de l'export portent `0x02000000`, un cadre précède les propriétés : nœud et nœud d'état (index compacts), 12 octets, puis un index compact de plus si le nœud n'est pas nul. Les acteurs d'une sauvegarde le portent.

**Propriété étiquetée**

1. Nom (index compact). `None` finit la liste.
2. Un octet : genre dans les bits 0 à 3, code de taille dans les bits 4 à 6, marque dans le bit 7.
3. Pour une structure, le nom de son type (index compact).
4. Taille : codes 0 à 4 pour 1, 2, 4, 12 et 16 octets ; 5, 6 et 7 pour une taille écrite sur un u8, un u16 ou un i32.
5. Si la marque est mise, le rang dans un tableau statique : un octet jusqu'à 127 ; deux octets si les deux bits hauts valent `10` ; quatre s'ils valent `11` ; poids fort d'abord, sans ces deux bits.
6. La valeur. Un booléen n'en a pas : sa valeur est la marque, et il n'a jamais de rang.

| Genre | Valeur |
|---|---|
| 1 | octet |
| 2 | entier (i32) |
| 3 | booléen |
| 4 | réel (f32) |
| 5, 8 | référence d'objet, de classe (index compact) |
| 6 | nom (index compact) |
| 9 | tableau : nombre (index compact), puis ses éléments |
| 10 | structure |
| 13 | texte : longueur (index compact), puis latin-1, ou UTF-16 si la longueur est négative ; zéro final compris |

Dans un paquet Unreal 2, une structure et chaque élément d'un tableau de structures sont eux-mêmes une liste de propriétés étiquetées, sur 8 niveaux au plus. Une valeur qui ne se lit pas ainsi est rendue en octets bruts. Seules les propriétés qui diffèrent du défaut sont écrites.

**Texture.** Après les propriétés : nombre de niveaux (u8), puis le premier niveau : position de sa fin (i32), taille (index compact), pixels, largeur et hauteur (i32, 2 048 au plus). La propriété `Format` vaut 0 ou manque (256 couleurs), 3 (DXT1), 5 (RGBA8, écrit B V R A) ou 8 (DXT5). `Palette` désigne la palette, `bMasked` rend l'indice 0 transparent.

**Palette.** Après les propriétés : nombre de couleurs (index compact, 256 au plus), puis R, V, B, A sur 4 octets.

**Musique (`.umx`).** Pas de propriété, puis : nom du format (index compact), position de la fin du flux (i32), taille (index compact), octets du morceau.

## EN

**State frame.** When the export flags hold `0x02000000`, a frame comes before the properties: node and state node (compact indices), 12 bytes, then one more compact index if the node is not zero. The actors of a save file have one.

**Tagged property**

1. Name (compact index). `None` ends the list.
2. One byte: kind in bits 0 to 3, size code in bits 4 to 6, mark in bit 7.
3. For a struct, the name of its type (compact index).
4. Size: codes 0 to 4 for 1, 2, 4, 12 and 16 bytes; 5, 6 and 7 for a size written as a u8, a u16 or an i32.
5. If the mark is set, the rank in a static array: one byte up to 127; two bytes if the two high bits are `10`; four if they are `11`; high byte first, without those two bits.
6. The value. A boolean has none: its value is the mark, and it never has a rank.

| Kind | Value |
|---|---|
| 1 | byte |
| 2 | integer (i32) |
| 3 | boolean |
| 4 | float (f32) |
| 5, 8 | object, class reference (compact index) |
| 6 | name (compact index) |
| 9 | array: count (compact index), then its elements |
| 10 | struct |
| 13 | text: length (compact index), then Latin-1, or UTF-16 if the length is negative; trailing zero included |

In an Unreal 2 package, a struct and each element of an array of structs are themselves a list of tagged properties, at most 8 levels deep. A value that does not read this way is returned as raw bytes. Only properties that differ from the default are written.

**Texture.** After the properties: number of levels (u8), then the first level: offset of its end (i32), size (compact index), pixels, width and height (i32, at most 2,048). The `Format` property is 0 or missing (256 colours), 3 (DXT1), 5 (RGBA8, stored B G R A) or 8 (DXT5). `Palette` points to the palette, `bMasked` makes index 0 transparent.

**Palette.** After the properties: number of colours (compact index, at most 256), then R, G, B, A on 4 bytes.

**Music (`.umx`).** No properties, then: format name (compact index), offset of the end of the stream (i32), size (compact index), bytes of the track.
