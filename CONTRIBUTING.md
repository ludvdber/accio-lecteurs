# Participer · Contributing

**FR** · [EN](#english)

Merci de votre aide. Ce dépôt lit des fichiers venus du disque des joueurs : la règle d'or est qu'un fichier mal formé donne une erreur, jamais une panique ni une lecture hors du tampon.

**Ce qui aide le plus**

- Un format mal lu : le jeu, le fichier (son chemin dans le jeu, pas le fichier lui-même), ce qui est rendu et ce qui était attendu.
- Le sens d'un champ que ce dépôt saute : sa position, sa taille, et ce qui le prouve. Il rejoint alors [docs/formats/](docs/formats/).
- Un fichier qui fait planter un lecteur : c'est une faille, à signaler en privé ([SECURITY.md](SECURITY.md)).

**Une pull request**

1. Aucun fichier tiré d'un jeu, même un extrait : les tests fabriquent leurs propres fichiers.
2. Toute position lue passe par `Octets` ; toute taille venue du fichier est bornée avant d'allouer.
3. Un format qui change se décrit dans `docs/formats/` dans la même PR, en français et en anglais.
4. Avant d'envoyer :

```sh
rustup component add rustfmt
cargo fmt --all
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test -p accio-lecteurs --locked
```

La CI refait tout cela, passe chaque lecteur au fuzzing et vérifie les dépendances (`cargo deny`). Le code et les commentaires sont en français ; une PR en anglais est bienvenue, elle sera reprise.

Licence : en proposant du code, vous acceptez qu'il soit publié sous [GPL-3.0-only](LICENSE).

---

<a id="english"></a>

[FR](#participer--contributing) · **EN**

Thank you for helping. This repository reads files from players' disks: the golden rule is that a malformed file gives an error, never a panic or an out-of-bounds read.

**What helps most**

- A format read wrong: the game, the file (its path in the game, not the file itself), what is returned and what was expected.
- The meaning of a field this repository skips: its offset, its size, and what proves it. It then joins [docs/formats/](docs/formats/).
- A file that crashes a reader: that is a vulnerability, report it privately ([SECURITY.md](SECURITY.md)).

**A pull request**

1. No file taken from a game, not even an excerpt: tests craft their own files.
2. Every read offset goes through `Octets`; every size coming from the file is bounded before allocating.
3. A format that changes is described in `docs/formats/` in the same PR, in French and English.
4. Before sending:

```sh
rustup component add rustfmt
cargo fmt --all
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test -p accio-lecteurs --locked
```

CI runs all of this again, fuzzes every reader and checks dependencies (`cargo deny`). Code and comments are in French; a PR in English is welcome, it will be adapted.

License: by submitting code, you agree to its publication under [GPL-3.0-only](LICENSE).
