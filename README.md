# Chess to Learn Rust

Un jeu d’échecs en terminal pour apprendre Rust. Le projet utilise un tableau de 64 cases et encode chaque pièce sur un octet. Les trois premiers bits indiquent le type de pièce et le quatrième sa couleur.

<p align="center">
  <img src="docs/echiquier-terminal.png" width="336" alt="Échiquier dans le terminal en début de partie, avec les Blancs en bas et les Noirs en haut.">
</p>

## Lancer le jeu

Avec Rust et Cargo compatibles avec l’édition 2024, ouvre un terminal dans le dossier du dépôt et lance la commande suivante.

```sh
cargo run
```

L’affichage utilise les symboles d’échecs Unicode et les couleurs ANSI. Le programme utilise uniquement la bibliothèque standard de Rust.

## Jouer

Les Blancs commencent. Saisis la case de départ et la case d’arrivée en minuscules, séparées par une espace. Valide chaque coup avec Entrée.

```text
e2 e4
e7 e5
g1 f3
quit
```

La commande `quit` ferme le jeu.

## État du projet

Le plateau s’affiche, les pièces se déplacent et les tours alternent. Les règles de déplacement, la détection des échecs et la fin de partie restent à implémenter. Le programme accepte donc encore des coups illégaux.

Le code du jeu se trouve dans [src/main.rs](src/main.rs).
