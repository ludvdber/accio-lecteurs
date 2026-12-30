# Cinématiques VP6 d'EA · EA VP6 movies

Module `vp6` (HP4 à HP8). · Module `vp6` (HP4 to HP8).

## FR

Une suite de blocs : étiquette (4 octets), taille du bloc entier (u32), contenu. Le premier est `MVhd` :

| Position | Sens |
|---|---|
| 0x04 | taille du bloc (32) |
| 0x10 | nombre d'images (u32) |
| 0x18 | cadence : numérateur puis dénominateur (u32, u32), jamais nuls |

Puis une image par bloc : `MV0K` pour une image complète, `MV0F` pour une image qui ne dit que ce qui change depuis la précédente. Le fichier n'a pas d'index : le lecteur rend la place des images complètes, les seules où une lecture peut commencer. Aucune image n'est décodée.

## EN

A sequence of chunks: tag (4 bytes), size of the whole chunk (u32), content. The first one is `MVhd`:

| Offset | Meaning |
|---|---|
| 0x04 | chunk size (32) |
| 0x10 | number of frames (u32) |
| 0x18 | frame rate: numerator then denominator (u32, u32), never zero |

Then one frame per chunk: `MV0K` for a full frame, `MV0F` for a frame that only holds what changed since the previous one. The file has no index: the reader returns the position of full frames, the only ones playback can start from. No frame is decoded.
