"""Le module natif du launcher : les lecteurs Rust des formats des jeux (`lecteurs/`)."""

import os
from collections.abc import Callable, Iterator

Point = tuple[float, float, float]
UV = tuple[float, float]

def lire_fpm(donnees: bytes, decalage: int = 0, hausse: float = 0.0, exclure: str = "",
             ) -> tuple[list[Point], list[tuple[tuple[int, int, int], tuple[UV, UV, UV], str]]]:
    """Points et triangles (sommets, UV, texture) du niveau de détail 0 d'un FPM4 ou FPM8 ;
    ValueError si le fichier ne se lit pas comme relevé."""

def decoder_dxt(donnees: bytes, largeur: int, hauteur: int, dxt1: bool) -> bytes:
    """Pixels B V R A d'une image DXT1 ou DXT5 (côtés multiples de 4) ; ValueError si tronquée."""

def a_de_la_transparence(pixels: bytes) -> bool:
    """Vrai si un pixel B V R A au moins a un alpha sous 128."""

Tableau = tuple[int, int]   # (position dans le paquet, nombre d'éléments)

def animation_ue1(donnees: bytes, debut: int, fin: int, noms: int) -> tuple[
        list[int],
        list[tuple[int, int, float, int, list[int], list[tuple[int, int, int, int, int, float, float]]]],
        Tableau, Tableau, Tableau]:
    """En-têtes d'un `Animation` d'Unreal 1 (HP1, HP2), bornes vérifiées : indices des noms des os,
    mouvements (nom, groupe, durée, images, rangs des os, pistes (iq, ip, it, nq, npos, échelle,
    pas)), puis les tableaux des rotations, des positions et des temps ; ValueError hors format."""

def animation_ue2(donnees: bytes, debut: int, fin: int, noms: int) -> tuple[
        list[int],
        list[tuple[int, int | None, int, float, list[int], list[tuple[int, int, int, int, int, int]]]]]:
    """En-têtes d'un `MeshAnimation` d'Unreal 2 (HP3) : indices des noms des os, mouvements (nom,
    groupe ou None, images, cadence, rangs des os, pistes à plat : position et nombre des rotations,
    des positions et des temps) ;
    ValueError hors format."""

Quat = tuple[float, float, float, float]
Face = tuple[tuple[int, int, int], tuple[UV, UV, UV], int]
Os = tuple[int, Quat, Point, int]                 # nom, rotation, position, parent
Influence = tuple[int, int, float, Point]          # point, os, poids, point dans le repère de l'os

def maillage_ue1(donnees: bytes, debut: int, fin: int, noms: int) -> tuple[
        list[int], list[tuple[int, int]], list[Point], list[Face], list[Os], list[Influence],
        Point, Point, int]:
    """Un `SkeletalMesh` d'Unreal 1 (HP1, HP2) en pose de référence, bornes vérifiées : textures
    (références d'objets), matériaux (drapeaux, rang de la texture), points placés, faces (sommets,
    UV, matériau), os, influences, origine, échelle, animation (référence) ; ValueError hors format."""

def maillage_ue2(donnees: bytes, debut: int, fin: int, noms: int) -> tuple[
        list[int], list[tuple[int, int]], list[Point], list[Face], list[Os], list[Influence],
        tuple[Quat, float, Point], int]:
    """Un `SkeletalMesh` d'Unreal 2 (HP3), debout, l'origine nulle et l'échelle 1 : références des
    matériaux, matériaux, points, faces, os, influences, repère (rotation, échelle, origine),
    animation ; ValueError hors format."""

def tourner(q: Quat, points: tuple[Point, ...]) -> tuple[Point, ...]:
    """Les points tournés par le quaternion `q`."""

class Peau:
    """Les os et la peau d'un modèle, prêts à recalculer ses points à chaque image."""

    def __init__(self, os: list[tuple[Quat, Point, int]], influences: list[Influence],
                 repos: tuple[Point, ...], origine: Point, echelle: Point) -> None:
        """ValueError si un os vient avant son parent ou si un rang sort de ses tableaux."""

    def monde(self, retouches: dict[int, Quat] | None = None,
              locaux: dict[int, tuple[Quat, Point]] | None = None) -> list[tuple[Quat, Point]]:
        """(rotation, position) de chaque os dans le repère du modèle."""

    def points(self, retouches: dict[int, Quat] | None = None,
               locaux: dict[int, tuple[Quat, Point]] | None = None,
               tourner: Quat | None = None) -> tuple[Point, ...]:
        """Les points pondérés par les os posés, tournés par `tourner` s'il est donné."""

def tables_ue(donnees: bytes) -> tuple[list[str], list[tuple[int, int]],
                                       list[tuple[int, int, int, int, int, int]]]:
    """Les tables d'un paquet Unreal (HP1 à HP3) : noms, imports (objet qui le contient, nom),
    exports (classe, parent, nom, drapeaux, taille, position), noms en indices vérifiés ;
    ValueError si le paquet ne se lit pas."""

class PaquetUe:
    """Un paquet Unreal de HP1 à HP3 (sauvegardes comprises) : ses tables, et ses objets lus à la demande. ValueError
    pour un autre fichier, ou un objet qui ne se lit pas."""

    donnees: bytes
    noms: list[str]

    def __init__(self, donnees: bytes) -> None: ...

    def nom_objet(self, reference: int) -> str:
        """Le nom d'un objet référencé : export si positif, import si négatif, vide pour 0."""

    def paquet_de(self, reference: int) -> str:
        """Le paquet d'où vient un import ; vide pour un export ou une référence hors table."""

    def parent(self, nom: str) -> str:
        """La classe dont hérite l'export `nom` ; vide s'il n'y en a pas."""

    def classes(self, prefixe: str) -> dict[str, bytes]:
        """Les classes définies ici dont le nom commence par `prefixe` (casse ignorée), avec leurs octets."""

    def objet(self, nom: str, classe: str) -> tuple[int, int] | None:
        """(position après les propriétés, fin) du premier export `nom` de `classe`."""

    def proprietes_dans(self, octets: bytes, debut: int = 0) -> list[tuple[str, int, int, bytes | bool]]:
        """(nom, rang, genre, valeur brute) des propriétés étiquetées de `octets`, jusqu'au nom `None`."""

    def proprietes(self, classe: str) -> list[tuple[str, int, int, bytes | bool]] | None:
        """Les propriétés brutes du premier objet de `classe`."""

    def lues(self, classe: str) -> list[tuple[str, int, object]] | None:
        """(nom, rang, valeur) des propriétés du premier objet de `classe` : bool, int, float, str, liste de
        propriétés (structure), liste de listes (tableau de structures), bytes pour ce qui n'est pas relevé."""

    def proprietes_de(self, nom: str) -> tuple[str, dict[str, bytes | bool]] | None:
        """(classe, propriétés brutes) du premier export `nom` qui a des données."""

    def texture(self, nom: str) -> tuple[int, int, bytes, list[tuple[int, int, int, int]], bool] | None:
        """(largeur, hauteur, indices, 256 couleurs r v b a, indice 0 transparent) d'une texture à palette."""

    def texture_32(self, nom: str) -> tuple[int, int, bytes] | None:
        """(largeur, hauteur, pixels B V R A) d'une texture RGBA8, DXT1 ou DXT5."""

    def musique(self) -> tuple[str, bytes] | None:
        """(format en minuscules, octets) du premier morceau d'un paquet de musique (`.umx`)."""

def index_compact_ue(octets: bytes, position: int = 0) -> tuple[int, int]:
    """L'entier compact d'Unreal en `position` : (valeur, position après lui)."""

def chaine_ue(octets: bytes) -> str | None:
    """Le texte d'une propriété chaîne d'Unreal ; None s'il ne se décode pas."""

def elements_strm(flux: bytes) -> list[tuple[int, str, int, int]]:
    """(type, nom, début, taille) de chaque élément d'un flux STRM d'EA ; ValueError s'il n'est pas complet."""

def bgra_de_palette(indices: bytes, palette: list[tuple[int, int, int, int]], masquee: bool) -> bytes:
    """Pixels B V R A d'une image à palette : un indice hors de la palette est transparent, l'indice 0
    aussi si `masquee`."""

Cles = tuple[tuple[Quat, ...], tuple[Point, ...], tuple[float, ...]]   # rotations, positions, temps

def cles_ue1(donnees: bytes, rotations: int, positions: int, temps: int,
             pistes: list[tuple[int, int, int, int, int, float, float]]) -> list[Cles]:
    """Les clés décodées des pistes d'un mouvement de HP1-HP2 (pistes et tableaux rendus par
    `animation_ue1`) ; ValueError hors du tampon."""

def cles_ue2(donnees: bytes, pistes: list[tuple[int, int, int, int, int, int]], racines: list[bool],
             cadence: float, repere: tuple[Quat, float, Point]) -> list[Cles]:
    """Les clés décodées des pistes d'un mouvement de HP3 (pistes rendues par `animation_ue2`), la
    piste de la racine redressée par `repere` ; ValueError hors du tampon."""


class Empreintes:
    """Les empreintes SHA-256 de `chemins`, calculées en arrière-plan par `fils` fils (0 : les cœurs de la
    machine, au plus 8). Le travail part à la construction."""

    def __init__(self, chemins: list[str] | list[os.PathLike[str]], fils: int = 0) -> None: ...

    @property
    def total(self) -> int:
        """La somme des tailles des fichiers au départ."""

    def avance(self) -> tuple[int, str]:
        """(octets lus, dernier fichier commencé)."""

    def annuler(self) -> None:
        """Arrête les fils au prochain bloc ; les fichiers pas finis rendent l'erreur « annulé »."""

    def fini(self) -> bool: ...

    def resultats(self) -> list[tuple[str, int, str]]:
        """(sha256 hexadécimal, taille, "") ou ("", 0, erreur) pour chaque fichier, dans l'ordre donné ; attend
        la fin sans tenir le GIL. Une seule fois : ValueError ensuite."""

def partie_qwc(donnees: bytes) -> tuple[
        list[tuple[int, int]], int | None, int | None,
        list[tuple[int, int, int, float, tuple[float, float, float]]]]:
    """Une partie de Coupe du Monde de Quidditch : cartes possédées (groupe, rang ; 104 en 15
    groupes), cartes gagnées, records battus (None s'ils n'y sont pas), et les défis des maisons
    (maison, rang, état, temps du joueur, trois temps à battre) ; ValueError hors format."""

def textes_ccd(donnees: bytes, empreintes: list[int]) -> list[str | None]:
    """Les textes d'une langue de Coupe du Monde de Quidditch (`language/*.ccd`) aux empreintes demandées, dans
    l'ordre ; None pour une empreinte absente, ValueError hors format."""

def images_ccd(donnees: bytes, reduction: int) -> list[tuple[str, int, int, bytes]]:
    """Les illustrations d'un groupe de cartes (`VCPC*.ccd`) : (nom, largeur, hauteur, B V R A opaque), réduites
    `reduction` fois (1 à 16) ; ValueError hors format."""

def modele_qwc(donnees: bytes, rang: int) -> tuple[
        list[str], list[Face], list[Influence], list[tuple[str, int, int, bytes]]] | None:
    """Le `rang`-ième joueur d'une équipe de Quidditch (`teams/*.ccd`), balai compris : matériaux (nom de texture),
    faces, influences (une par point : le point dans le repère de son os), images (nom, largeur, hauteur,
    B V R A) ; None s'il n'y en a pas tant, ValueError hors format."""

def mouvements_qwc(donnees: bytes, os: int, noms: list[str]) -> tuple[
        list[tuple[str, int]], list[tuple[str, int, float, list[tuple[int, Cles]]]]]:
    """Le squelette de `os` os de `root/Anims.ccd` (nom, rang du parent) et ceux des mouvements demandés que le
    fichier contient : nom, nombre d'images, cadence, pistes (rang de l'os, clés décodées) ; ValueError hors
    format."""

def entrees_big(chemin: str | os.PathLike[str]) -> list[tuple[str, int, int]] | None:
    """Les entrées d'une archive EA « BIGF » ou « BIG4 » : (nom tel quel, début, taille), dans l'ordre de la table,
    sans vérifier qu'elles tiennent dans l'archive ; None pour un autre fichier, OSError s'il ne s'ouvre pas."""

def flux_schl(chemin: str | os.PathLike[str], debut: int, fin: int) -> list[tuple[int, int]]:
    """(début, taille) de chaque flux audio SCHl…SCEl entier entre `debut` et `fin`, remplissage sauté."""

def flux_schl_a(chemin: str | os.PathLike[str], debut: int, fin: int) -> tuple[int, int] | None:
    """(début, taille) du flux SCHl qui commence en `debut`, derrière son en-tête ADAT s'il en a un ; None sinon."""

def noms_shpi(flux: bytes) -> list[tuple[str, int]]:
    """Le nom complet de chaque image des blocs SHPI du flux et la position de son en-tête, sans doublon."""

def image_shpi(flux: bytes, position: int, cote_max: int) -> tuple[int, int, bytes] | None:
    """(largeur, hauteur, pixels B V R A) de l'image DXT dont l'en-tête est en `position`, au premier niveau de mip
    qui tient dans `cote_max` ; None pour un autre codage ou une image tronquée."""

def entete_vp6(chemin: str | os.PathLike[str]) -> tuple[bytes, int, int, int] | None:
    """L'en-tête d'un `.vp6` d'EA : (bloc MVhd, numérateur et dénominateur de la cadence, images annoncées) ; None
    pour un autre fichier."""

def index_vp6(chemin: str | os.PathLike[str]) -> tuple[
        tuple[bytes, int, int, int], tuple[int, list[tuple[int, int]]]] | None:
    """L'en-tête d'un `.vp6`, puis (nombre d'images, images complètes (numéro, position du bloc))."""

def echantillon_ea(banque: bytes, numero: int) -> tuple[int, bytes]:
    """(fréquence, PCM 16 bits petit-boutiste mono) de l'échantillon `numero` (à partir de 1) d'une banque BNKl ;
    ValueError s'il n'y est pas."""

def table_sons_ea(flux: bytes, banque: str) -> list[tuple[int, list[int]]]:
    """La table des sons d'une banque de HP4 : (hachage FNV-1 du nom du son, numéros de ses échantillons)."""

class ImageIso:
    """Une image de disque ISO 9660 ou Joliet ouverte en lecture (`.iso`, `.bin`, `.img`) ; ValueError si ce n'en est
    pas une ou si elle est abîmée, OSError si elle ne s'ouvre pas."""

    def __init__(self, chemin: str | os.PathLike[str]) -> None: ...

    def fichiers(self) -> list[tuple[str, list[tuple[int, int]]]]:
        """Tous les fichiers : (chemin, étendues (premier secteur, octets)), triés par chemin sans la casse."""

    def secteurs(self, premier: int, nombre: int) -> bytes:
        """Le contenu de `nombre` secteurs de 2 048 octets ; plus court si l'image s'arrête avant."""

    def fermer(self) -> None:
        """Ferme le fichier ; toute lecture ensuite lève ValueError."""

class Cabinet:
    """Un jeu de cabinets InstallShield 6 et suivants. `lire(nom, position, octets)` rend les octets demandés de
    `<base>1.hdr`, `<base>1.cab`… (moins à la fin du fichier), None si ce fichier manque ; ce qu'elle lève remonte.
    ValueError si le cabinet est abîmé ou d'un autre format."""

    def __init__(self, lire: Callable[[str, int, int], bytes | None], base: str = "data") -> None: ...

    def fichiers(self) -> list[tuple[str, int, bool]]:
        """(chemin, taille, a un contenu) de chaque entrée de la table, dans l'ordre."""

    def contenu(self, index: int) -> Iterator[bytes]:
        """Le contenu décompressé d'une entrée, par morceaux ; jamais plus que la taille annoncée."""

def uniques_shpi(flux: bytes, nom: bytes) -> list[int]:
    """La position de l'image de chaque bloc SHPI à une seule image de nom court `nom` (4 octets)."""

def image_palette_shpi(flux: bytes, position: int) -> tuple[int, int, bytes] | None:
    """(largeur, hauteur, pixels B V R A) de l'image SHPI à palette (code 0x7B) dont l'en-tête est en `position`."""

def fiches_hp4(donnees: bytes) -> list[tuple[int, str, str, str, int, int]]:
    """(numéro de 1 à 3, nom, jour, heure, rang, boucliers) de chaque emplacement occupé de `HPGOF`, dont l'en-tête
    suffit ; ValueError hors format."""

def entites_hp4(corps: bytes) -> list[tuple[str, list[tuple[int, bytes]]]]:
    """(nom, [(attribut, valeur brute)]) de chaque entité du corps d'un emplacement de HP4."""

def parties_hp5(donnees: bytes) -> list[tuple[int, list[int], int, int, int | None, bytes | None]]:
    """(numéro de 1 à 3, date, pourcentage, chapitre, points de découverte, drapeaux) de chaque emplacement de
    `HPOOTP` ; les deux derniers valent None sans son corps. Date : année, mois, jour de la semaine, jour, heure,
    minute, seconde. ValueError hors format."""

def partie_hp6(donnees: bytes) -> tuple[list[int], list[tuple[int, list[tuple[int, int]]]]]:
    """(date, [(section, [(clé, valeur)])]) de `HPHBP0` à `HPHBP2` ; ValueError hors format."""

def partie_hp7(donnees: bytes) -> list[tuple[str, int | float]]:
    """(nom, valeur) de chaque nom d'`auto.sav` (HP7, HP8), 0 pour un nom sans valeur ; ValueError hors format."""

def textes_loc(flux: bytes) -> list[str]:
    """Les textes de la plus grande table LOCH/LOCL d'un flux de HP4, par rang ; vide sans table."""

def rangs_loc(flux: bytes) -> list[tuple[int, int]]:
    """(empreinte de la clé, rang du texte) d'un flux de HP4 ; vide sans ce bloc."""

def textes_tx(flux: bytes) -> list[tuple[int, str]]:
    """(empreinte de la clé, texte) de chaque texte des tables TX d'un flux de HP6."""
