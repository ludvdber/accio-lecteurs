# Accio Lecteurs

**FR** · [EN](#english)

Les lecteurs des fichiers des jeux Harry Potter sur PC (2001–2011), écrits en Rust. Ce sont eux qu'[Accio Launcher](https://github.com/ludvdber/AccioLauncher) utilise pour afficher les modèles 3D, les textures et les animations des jeux.

| Format | Jeux | Module |
|---|---|---|
| Paquets Unreal 1 et 2, sauvegardes comprises : tables des noms, des imports et des exports | HP1 à HP3 | `paquet_ue` |
| Modèles (`SkeletalMesh`), os et peau, pose à chaque image | HP1 à HP3 | `maillages_ue`, `peau` |
| Animations (`Animation`, `MeshAnimation`) | HP1 à HP3 | `ue` |
| Images à palette Unreal | HP1 à HP3 | `palette` |
| Modèles FPM d'EA (FPM4, FPM8) | HP5, HP6 | `fpm` |
| Textures compressées DXT1 et DXT5 | HP3 à HP6 | `dxt` |
| Partie de la Coupe du Monde de Quidditch : cartes possédées, cartes gagnées, records, défis | Quidditch | `partie_qwc` |
| Empreintes SHA-256 des fichiers d'une copie importée, sur plusieurs cœurs | HP1 à HP7 | `empreintes` |

Chaque format est décrit champ par champ dans [docs/formats/](docs/formats/).

### Ce qui compte ici

- **Les fichiers viennent du disque de l'utilisateur.** Aucune lecture ne sort du tampon, et un fichier mal formé donne une erreur, jamais une panique.
- **Chaque lecteur est passé au fuzzing** (`fuzz/`, cargo-fuzz avec AddressSanitizer) : jamais de panique, et ce qui est rendu se tient.
- **Une seule dépendance** pour la bibliothèque : `sha2` (RustCrypto), pour les empreintes. Le module Python (`python/`, PyO3, abi3 à partir de Python 3.12) est celui qu'importe le launcher, sous le nom `accio_lecteurs`.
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

Readers for the file formats of the Harry Potter PC games (2001–2011), written in Rust. [Accio Launcher](https://github.com/ludvdber/AccioLauncher) uses them to display the games' 3D models, textures and animations.

| Format | Games | Module |
|---|---|---|
| Unreal 1 and 2 packages, save files included: name, import and export tables | HP1 to HP3 | `paquet_ue` |
| Meshes (`SkeletalMesh`), bones and skin, posed every frame | HP1 to HP3 | `maillages_ue`, `peau` |
| Animations (`Animation`, `MeshAnimation`) | HP1 to HP3 | `ue` |
| Unreal palette images | HP1 to HP3 | `palette` |
| EA FPM models (FPM4, FPM8) | HP5, HP6 | `fpm` |
| DXT1 and DXT5 compressed textures | HP3 to HP6 | `dxt` |
| Quidditch World Cup save: cards owned, cards won, records, challenges | Quidditch | `partie_qwc` |
| SHA-256 fingerprints of an imported copy's files, on several cores | HP1 to HP7 | `empreintes` |

Each format is described field by field in [docs/formats/](docs/formats/).

### What matters here

- **Files come from the user's disk.** No read leaves the buffer, and a malformed file gives an error, never a panic.
- **Every reader is fuzzed** (`fuzz/`, cargo-fuzz with AddressSanitizer): no panic, and whatever is returned is consistent.
- **A single dependency** for the library: `sha2` (RustCrypto), for the fingerprints. The Python module (`python/`, PyO3, abi3 from Python 3.12) is the one the launcher imports as `accio_lecteurs`.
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
