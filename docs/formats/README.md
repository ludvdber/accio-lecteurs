# Formats · Formats

**FR** — Un fichier par format : ce que les lecteurs savent lire, champ par champ, et dans quel jeu. Les positions sont en octets, en hexadécimal, petit-boutiste. Ce qui n'est pas écrit ici n'est pas lu : un fichier qui s'en écarte donne une erreur.

**EN** — One file per format: what the readers can read, field by field, and in which game. Offsets are in bytes, hexadecimal, little-endian. Whatever is not written here is not read: a file that departs from it gives an error.

| Format | Jeux · Games | Fichier · File | Module |
|---|---|---|---|
| Paquets Unreal 1 et 2 · Unreal 1 and 2 packages | HP1–HP3 | [paquets_unreal.md](paquets_unreal.md) | `paquet_ue` |
| Propriétés, textures et palettes Unreal · Unreal properties, textures and palettes | HP1–HP3 | [objets_unreal.md](objets_unreal.md) | `objets_ue` |
| Modèles `SkeletalMesh` · Meshes | HP1–HP3 | [modeles_unreal.md](modeles_unreal.md) | `maillages_ue`, `peau` |
| Animations `Animation`, `MeshAnimation` | HP1–HP3 | [animations_unreal.md](animations_unreal.md) | `ue` |
| Modèles FPM d'EA · EA FPM models | HP5, HP6 | [fpm.md](fpm.md) | `fpm` |
| Flux STRM d'EA · EA STRM streams | HP5, HP6 | [strm.md](strm.md) | `strm` |
| Images SHPI, DXT1, DXT5, palettes · Images | HP1–HP6 | [images.md](images.md) | `shpi`, `dxt`, `palette` |
| Archives BIG, flux SCHl · Archives, streams | HP4–HP6 | [archives_ea.md](archives_ea.md) | `big`, `schl` |
| Banques BNKl, EA-XA · Sound banks | HP4 | [banques_ea.md](banques_ea.md) | `banque_ea` |
| Cinématiques VP6 · VP6 movies | HP4–HP8 | [vp6.md](vp6.md) | `vp6` |
| Parties enregistrées · Saved games | HP4–HP8 | [parties.md](parties.md) | `parties` |
| Textes d'EA · EA texts | HP4, HP6 | [textes_ea.md](textes_ea.md) | `textes_ea` |
| Partie de Quidditch · Quidditch save | Quidditch | [partie_qwc.md](partie_qwc.md) | `partie_qwc` |
| Images de disque · Disc images | HP1–HP7 | [iso.md](iso.md) | `iso` |
| Cabinets InstallShield · InstallShield cabinets | HP1, HP2 | [installshield.md](installshield.md) | `installshield` |
| Textes et cartes de Quidditch · Quidditch texts and cards | Quidditch | [ccd.md](ccd.md) | `ccd` |
| Joueurs de Quidditch · Quidditch players | Quidditch | [modeles_qwc.md](modeles_qwc.md) | `modeles_qwc` |

Un champ dont vous avez trouvé le sens, ou un fichier qui ne se lit pas comme écrit ici : ouvrez un ticket. · A field whose meaning you found, or a file that does not read as written here: open an issue.
