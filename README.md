# Accio Lecteurs

**FR** · [EN](#english)

Les lecteurs des fichiers des jeux Harry Potter sur PC (2001–2011), écrits en Rust. [Accio Launcher](https://github.com/ludvdber/AccioLauncher) s'en sert pour afficher les modèles 3D, les textures et les animations des jeux et pour importer une copie des disques ; il installe la roue publiée ici.

| Format | Jeux | Module |
|---|---|---|
| Paquets Unreal 1 et 2, sauvegardes comprises : tables des noms, des imports et des exports | HP1 à HP3 | `paquet_ue` |
| Objets d'un paquet Unreal : propriétés, textures, palettes | HP1 à HP3 | `objets_ue` |
| Modèles (`SkeletalMesh`), os et peau, pose à chaque image | HP1 à HP3 | `maillages_ue`, `peau` |
| Animations (`Animation`, `MeshAnimation`) | HP1 à HP3 | `ue` |
| Images à palette Unreal | HP1 à HP3 | `palette` |
| Modèles FPM d'EA (FPM4, FPM8) | HP5, HP6 | `fpm` |
| Flux STRM d'EA (`.str`, `.shd`, `.ffs`) | HP5, HP6 | `strm` |
| Textures compressées DXT1 et DXT5 | HP3 à HP6 | `dxt` |
| Parties enregistrées, en lecture seule | HP4 à HP8 | `parties` |
| Tables de textes d'EA (`LOCH`, `TX`) | HP4, HP6 | `textes_ea` |
| Partie de la Coupe du Monde de Quidditch : cartes possédées, cartes gagnées, records, défis | Quidditch | `partie_qwc` |
| Archives BIG et flux audio SCHl d'EA | HP4 à HP6 | `big`, `schl` |
| Blocs d'images SHPI d'EA | HP4 à HP6 | `shpi` |
| Banques de sons BNKl et codage EA-XA | HP4 | `banque_ea` |
| Index des cinématiques VP6 d'EA | HP4 à HP8 | `vp6` |
| Textes et illustrations des cartes de la Coupe du Monde de Quidditch (`.ccd`) | Quidditch | `ccd` |
| Joueurs de la Coupe du Monde de Quidditch : modèles, squelette, mouvements, textures | Quidditch | `modeles_qwc` |
| Images de disque ISO 9660 et Joliet (`.iso`, `.bin`, `.img`) | HP1 à HP7 | `iso` |
| Cabinets InstallShield 6 (`data1.hdr`, `data1.cab`…) | HP1, HP2 | `installshield` |
| Empreintes SHA-256 des fichiers d'une copie importée, sur plusieurs cœurs | tous | `empreintes` |

Chaque format est décrit champ par champ dans [docs/formats/](docs/formats/).

### Ce qui compte ici

- **Les fichiers viennent du disque de l'utilisateur.** Aucune lecture ne sort du tampon, et un fichier mal formé donne une erreur, jamais une panique.
- **Chaque lecteur est passé au fuzzing** (`fuzz/`, cargo-fuzz avec AddressSanitizer) : jamais de panique, et ce qui est rendu se tient.
- **Deux dépendances** pour la bibliothèque : `sha2` (RustCrypto), pour les empreintes, et `miniz_oxide`, pour les cabinets. Le module Python (`python/`, PyO3, abi3, Python 3.12 ou plus récent) s'importe sous le nom `accio_lecteurs`, comme celui du launcher.
- **Aucun fichier tiré des jeux dans ce dépôt.** Les tests fabriquent leurs propres fichiers.
- **Dépendances vérifiées** à chaque push et chaque lundi (`cargo deny`) : failles connues, licences, crates.io seul.

### Construire

```sh
cargo test -p accio-lecteurs --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
pip install maturin && maturin build --release --locked -m python/Cargo.toml   # le module Python
```

La version de Rust est fixée par `rust-toolchain.toml` ; rustup l'installe au besoin.

Chaque [release](https://github.com/ludvdber/accio-lecteurs/releases) porte les roues du module Python pour Windows x64 et Linux x86_64 (glibc 2.35), construites par GitHub Actions depuis le tag, avec `SHA256SUMS` et une attestation de provenance (`gh attestation verify <roue> -R ludvdber/accio-lecteurs`).

### Participer

Les retours sont bienvenus, surtout ceux-ci :
- un format mal lu ;
- un champ dont le sens a été trouvé ;
- un fichier qui fait planter un lecteur.

Une faille de sécurité ne se signale pas dans un ticket public : voir [SECURITY.md](SECURITY.md). Pour proposer du code : [CONTRIBUTING.md](CONTRIBUTING.md).

Licence : [GPL-3.0-only](LICENSE). Harry Potter et les jeux appartiennent à leurs ayants droit ; ce projet n'est affilié ni à Warner Bros., ni à EA.

---

<a id="english"></a>

[FR](#accio-lecteurs) · **EN**

Readers for the file formats of the Harry Potter PC games (2001–2011), written in Rust. [Accio Launcher](https://github.com/ludvdber/AccioLauncher) uses them to display the games' 3D models, textures and animations and to import a copy of the discs; it installs the wheel published here.

| Format | Games | Module |
|---|---|---|
| Unreal 1 and 2 packages, save files included: name, import and export tables | HP1 to HP3 | `paquet_ue` |
| Objects of an Unreal package: properties, textures, palettes | HP1 to HP3 | `objets_ue` |
| Meshes (`SkeletalMesh`), bones and skin, posed every frame | HP1 to HP3 | `maillages_ue`, `peau` |
| Animations (`Animation`, `MeshAnimation`) | HP1 to HP3 | `ue` |
| Unreal palette images | HP1 to HP3 | `palette` |
| EA FPM models (FPM4, FPM8) | HP5, HP6 | `fpm` |
| EA STRM streams (`.str`, `.shd`, `.ffs`) | HP5, HP6 | `strm` |
| DXT1 and DXT5 compressed textures | HP3 to HP6 | `dxt` |
| Saved games, read-only | HP4 to HP8 | `parties` |
| EA text tables (`LOCH`, `TX`) | HP4, HP6 | `textes_ea` |
| Quidditch World Cup save: cards owned, cards won, records, challenges | Quidditch | `partie_qwc` |
| EA BIG archives and SCHl audio streams | HP4 to HP6 | `big`, `schl` |
| EA SHPI picture blocks | HP4 to HP6 | `shpi` |
| BNKl sound banks and EA-XA coding | HP4 | `banque_ea` |
| Index of EA VP6 movies | HP4 to HP8 | `vp6` |
| Quidditch World Cup texts and card pictures (`.ccd`) | Quidditch | `ccd` |
| Quidditch World Cup players: models, skeleton, movements, textures | Quidditch | `modeles_qwc` |
| ISO 9660 and Joliet disc images (`.iso`, `.bin`, `.img`) | HP1 to HP7 | `iso` |
| InstallShield 6 cabinets (`data1.hdr`, `data1.cab`…) | HP1, HP2 | `installshield` |
| SHA-256 fingerprints of an imported copy's files, on several cores | all | `empreintes` |

Each format is described field by field in [docs/formats/](docs/formats/).

### What matters here

- **Files come from the user's disk.** No read leaves the buffer, and a malformed file gives an error, never a panic.
- **Every reader is fuzzed** (`fuzz/`, cargo-fuzz with AddressSanitizer): no panic, and whatever is returned is consistent.
- **Two dependencies** for the library: `sha2` (RustCrypto), for the fingerprints, and `miniz_oxide`, for the cabinets. The Python module (`python/`, PyO3, abi3, Python 3.12 or later) is imported as `accio_lecteurs`, like the launcher's.
- **No files taken from the games in this repository.** Tests build their own files.
- **Dependencies checked** on every push and every Monday (`cargo deny`): known vulnerabilities, licenses, crates.io only.

### Building

```sh
cargo test -p accio-lecteurs --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
pip install maturin && maturin build --release --locked -m python/Cargo.toml   # the Python module
```

The Rust version is pinned in `rust-toolchain.toml`; rustup installs it when needed.

Each [release](https://github.com/ludvdber/accio-lecteurs/releases) carries the Python module's wheels for Windows x64 and Linux x86_64 (glibc 2.35), built by GitHub Actions from the tag, with `SHA256SUMS` and a provenance attestation (`gh attestation verify <wheel> -R ludvdber/accio-lecteurs`).

### Contributing

Feedback is welcome, especially:
- a format read wrongly;
- a field whose meaning you figured out;
- a file that crashes a reader.

Do not report security issues in a public issue: see [SECURITY.md](SECURITY.md). To submit code: [CONTRIBUTING.md](CONTRIBUTING.md).

License: [GPL-3.0-only](LICENSE). Harry Potter and the games belong to their respective owners; this project is affiliated with neither Warner Bros. nor EA.
