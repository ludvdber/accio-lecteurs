# Animations Unreal · Unreal animations

HP1, HP2 (`Animation`, Unreal 1) · HP3 (`MeshAnimation`, Unreal 2). Module `ue`. Le lecteur lit les en-têtes (os, mouvements, pistes, séquences) et vérifie toutes les bornes ; les clés restent dans le tampon, décodées au premier usage d'un mouvement. La lecture commence après les propriétés de l'objet et doit finir pile sur sa fin. · The reader reads the headers (bones, moves, tracks, sequences) and checks every bound; keys stay in the buffer, decoded when a move is first used. Reading starts after the object's properties and must end exactly at its end.

## FR

**Où les trouver.** L'objet que nomme la propriété `DefaultAnimation` du modèle ([modeles_unreal.md](modeles_unreal.md)). Dans HP3, le `MeshAnimation` porte le même nom que son modèle.

### `Animation` (HP1, HP2)

1. **Os de référence** : nom, drapeaux, parent.
2. **Mouvements** : vitesse de la racine, durée, os de départ, drapeaux, indices des os, puis pour chaque piste ses seuls en-têtes : drapeaux, nombre de rotations, de positions et de temps, échelle des positions (f32), durée d'une image en secondes (f32, 1/30).
3. **Séquences** : nom, groupe, première image, nombre d'images, notifications, cadence.
4. **Trois tableaux plats**, que les pistes consomment dans l'ordre :
   - rotations en 3 × int16 : chaque composante vaut `sin(entier × π/2 / 32767)`, et `w = √(1 − x² − y² − z²) ≥ 0` ;
   - positions en 3 × int16 × échelle / 32767 ;
   - temps sur un octet : le nombre d'images depuis la clé d'avant.

Il y a toujours autant de temps que de rotations. Une piste a une position (fixe), ou autant de positions que de rotations.

### `MeshAnimation` (HP3)

Version 4, puis :

1. **Os de référence** : nom, drapeaux, parent.
2. **Mouvements** : vitesse de la racine, durée en images, os de départ, drapeaux, indices des os, pistes, piste de la racine, un tableau vide.
3. **Séquences** : 4 octets, nom, groupes, première image, nombre d'images, notifications (temps, fonction, objet), cadence.

Une **piste** : drapeaux, rotations en `FQuat` réels, positions, temps en images. Les clés sont en clair. Elles suivent la convention du squelette (rotations conjuguées), et la piste de l'os 0 reçoit le même redressement que la racine du modèle.

## EN

**Where they live.** The object named by the mesh's `DefaultAnimation` property ([modeles_unreal.md](modeles_unreal.md)). In HP3, the `MeshAnimation` has the same name as its mesh.

### `Animation` (HP1, HP2)

1. **Reference bones**: name, flags, parent.
2. **Moves**: root speed, duration, start bone, flags, bone indices, then for each track only its headers: flags, rotation, position and time counts, position scale (f32), duration of a frame in seconds (f32, 1/30).
3. **Sequences**: name, group, first frame, frame count, notifies, rate.
4. **Three flat arrays**, consumed in order by the tracks:
   - rotations as 3 × int16: each component is `sin(integer × π/2 / 32767)`, and `w = √(1 − x² − y² − z²) ≥ 0`;
   - positions as 3 × int16 × scale / 32767;
   - times as one byte: the number of frames since the previous key.

There are always as many times as rotations. A track has one (fixed) position, or as many positions as rotations.

### `MeshAnimation` (HP3)

Version 4, then:

1. **Reference bones**: name, flags, parent.
2. **Moves**: root speed, duration in frames, start bone, flags, bone indices, tracks, root track, an empty array.
3. **Sequences**: 4 bytes, name, groups, first frame, frame count, notifies (time, function, object), rate.

A **track**: flags, rotations as float `FQuat`, positions, times in frames. Keys are stored plainly. They follow the skeleton's convention (conjugated rotations), and bone 0's track gets the same uprighting as the model's root.
