# Modèles Unreal (`SkeletalMesh`) · Unreal meshes

HP1 (Unreal 1, version 76) · HP2 (Unreal 1, version 79) · HP3 (Unreal 2, version 129). Modules `maillages_ue` (lecture) et `peau` (pose à chaque image). Un objet se trouve par la table des exports ([paquets_unreal.md](paquets_unreal.md)) ; la lecture commence après ses propriétés et doit finir pile sur sa fin.

## FR

**Où les trouver.**

| Jeu | Paquets |
|---|---|
| HP1 | personnages dans `System/HarryPotter.u` (`skharryMesh`, `skhermioneMesh`…), créatures et objets dans `HPModels.u` et `HProps.u` |
| HP3 | élèves et professeurs dans `Animations/HPCharacters_32.ukx`, créatures dans `HPCharacters.ukx`, objets animés dans `HProps.ukx` |

**Unreal 1.** Après les propriétés : les données de `UMesh` (boîtes, tableaux « paresseux », liste des textures, échelle et origine), celles de `ULodMesh` (faces, coins avec des UV sur un octet, matériaux), puis le squelette et les influences. Un tableau « paresseux » est précédé de la position de sa fin.

**Unreal 2 (`Version` 4).** Boîte et sphère, puis `ULodMesh` : matériaux, échelle, origine, rotation d'origine, tableaux de l'ancien format (tous vides), 86 octets de réglages de niveaux de détail et d'imposteur. Ensuite le squelette, l'animation par défaut, cinq tableaux d'attaches vides et les niveaux de détail. Le PREMIER niveau est le modèle entier :

- influences : poids, point, os ;
- coins : point et UV en réels ;
- faces : trois coins, matériau, auxiliaire ;
- points.

Chacun de ces tableaux est « paresseux ». Suivent les mêmes tableaux dans l'ancien format, puis 8 octets nuls.

**Os** (les deux versions) : nom, drapeaux, rotation, position, longueur, taille, nombre d'enfants, parent. Chaque parent doit être dans le squelette.

**Repère.** HP3 range le haut en −Y. La rotation d'origine (`RotOrigin`, un `FRotator` : un demi-tour vaut 32 768) le remet debout, appliquée comme le moteur : vecteur ligne × matrice. L'échelle et l'origine sont appliquées d'avance : le modèle rendu a l'origine nulle et l'échelle 1. Unreal 2 a Y à droite, la visionneuse à gauche : le lecteur change le signe de Y (points, os, clés) et le sens des faces, sinon l'écusson des élèves passe du côté droit.

**Pose** (`peau`) : toutes les rotations écrites se prennent conjuguées, racine comprise. Un point qu'aucun os ne porte garde sa place de repos.

**Matériaux de HP3** : des imports (`HPCharTextures.HP3Harry_CoakS`). Un `Shader` renvoie à son image par `Diffuse`, un `FinalBlend` par `Material`. `TwoSided` donne une face à deux côtés ; `AlphaTest` ou `OutputBlending` 1 (`OB_Masked`) une image découpée par sa transparence, au seuil `AlphaRef` s'il est donné.

## EN

**Where they live.**

| Game | Packages |
|---|---|
| HP1 | characters in `System/HarryPotter.u` (`skharryMesh`, `skhermioneMesh`…), creatures and props in `HPModels.u` and `HProps.u` |
| HP3 | students and teachers in `Animations/HPCharacters_32.ukx`, creatures in `HPCharacters.ukx`, animated props in `HProps.ukx` |

**Unreal 1.** After the properties: the `UMesh` data (boxes, "lazy" arrays, texture list, scale and origin), the `ULodMesh` data (faces, wedges with one-byte UVs, materials), then the skeleton and the weights. A "lazy" array is preceded by the offset of its end.

**Unreal 2 (`Version` 4).** Box and sphere, then `ULodMesh`: materials, scale, origin, origin rotation, old-format arrays (all empty), 86 bytes of level-of-detail and impostor settings. Then the skeleton, the default animation, five empty attachment arrays and the levels of detail. The FIRST level is the whole model:

- weights: weight, point, bone;
- wedges: point and float UVs;
- faces: three wedges, material, auxiliary;
- points.

Each of these arrays is "lazy". The same arrays follow in the old format, then 8 zero bytes.

**Bones** (both versions): name, flags, rotation, position, length, size, child count, parent. Every parent must be in the skeleton.

**Axes.** HP3 stores up as −Y. The origin rotation (`RotOrigin`, an `FRotator`: half a turn is 32,768) stands it up, applied as the engine does: row vector × matrix. Scale and origin are applied beforehand: the returned model has a zero origin and a scale of 1. Unreal 2 has Y to the right, the viewer to the left: the reader flips the sign of Y (points, bones, keys) and the winding of faces, otherwise the pupils' crest moves to the right side.

**Posing** (`peau`): every stored rotation is taken conjugated, root included. A point no bone holds keeps its rest position.

**HP3 materials**: imports (`HPCharTextures.HP3Harry_CoakS`). A `Shader` points to its image through `Diffuse`, a `FinalBlend` through `Material`. `TwoSided` gives a two-sided face; `AlphaTest` or `OutputBlending` 1 (`OB_Masked`) an image cut out by its transparency, at the `AlphaRef` threshold when given.
