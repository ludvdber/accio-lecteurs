# Flux STRM d'EA · EA STRM streams

HP5, HP6 (`.str`, `.str.shd`, `.str.ffs` des archives BIG · from the BIG archives). Module `strm`. Le lecteur rend le type, le nom, le début et la taille de chaque élément. · The reader returns the type, name, offset and size of each element.

## FR

Chaque bloc commence par une étiquette de 4 lettres écrite à l'envers (`MRTS` pour `STRM`) et sa taille (u32), en-tête de 8 octets compris. Toutes les positions partent du début du flux.

- **`STRM`** : le flux entier ; sa taille est celle du fichier.
- **`AGRP`** : un groupe d'éléments. Les groupes se suivent juste après l'en-tête ; tout autre bloc finit la lecture.
- **`ASET`**, dans un groupe : un élément. À +12 son type (u16), à +24 la position de ses données, à +28 leur taille, à +32 la position de son nom (latin-1, terminé par un zéro).

Le type `0x6B43` est un modèle ([fpm.md](fpm.md)). Un bloc de moins de 8 octets ou un élément hors du flux donne une erreur.

## EN

Each block starts with a 4-letter tag written backwards (`MRTS` for `STRM`) and its size (u32), 8-byte header included. All offsets are from the start of the stream.

- **`STRM`**: the whole stream; its size is the file size.
- **`AGRP`**: a group of elements. Groups follow one another right after the header; any other block ends the reading.
- **`ASET`**, inside a group: one element. At +12 its type (u16), at +24 the offset of its data, at +28 their size, at +32 the offset of its name (Latin-1, zero-terminated).

Type `0x6B43` is a model ([fpm.md](fpm.md)). A block under 8 bytes or an element outside the stream gives an error.
