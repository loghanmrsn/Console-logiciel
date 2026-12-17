# Console CIEL · Caramiel sur la place

Premier parcours Linux natif dans `rust-ciel/`. Référence Godot 4.6.3 sur `work` au commit `e705bb0614a91224d70671f7f5a32189f9c3c23a`. Le jeu Rust intègre les images et les collisions au binaire. Il fonctionne hors ligne, sans Godot et sans ouvrir de profil ou de sauvegarde.

## Jouer sur Raspberry Pi 4

Depuis le bureau de Raspberry Pi OS **64 bits** (Bookworm ou plus récent), avec SDL2 ≥ 2.0.12 et libpng 1.6. Les bibliothèques nécessaires sont `libSDL2-2.0.so.0`, `libpng16.so.16`, `libgcc_s.so.1` et la glibc. Sous Bookworm, les deux premières sont fournies par les paquets `libsdl2-2.0-0` et `libpng16-16`.

```bash
cd ~/Téléchargements
unzip Console_CIEL_Rust_Place_e705bb06.zip
cd Console_CIEL_Rust
chmod +x console-ciel-arm64
./console-ciel-arm64
```

En cas de difficulté, vérifier que `dpkg --print-architecture` indique `arm64` et que `ldd ./console-ciel-arm64` trouve les bibliothèques. Pour diagnostiquer un souci de pilote graphique, essayer `SDL_RENDER_DRIVER=software ./console-ciel-arm64`. Sur PC Linux x86-64, utiliser le second exécutable `./console-ciel-x86_64`.

| Action | Clavier |
| --- | --- |
| Changer de bouton | ← ou → |
| Confirmer | Entrée ou Espace |
| Marcher | Flèches ou ZQSD |
| Sprinter | Maintenir Maj en marchant |
| Pause et reprise | Échap ou P |
| Fermer | Quitter puis Entrée, ou Échap au menu initial |

## Compiler et tester les sources

Dans le dossier contenant Cargo.toml, avec Rust et Cargo (testé avec 1.85.1), un éditeur de liens C et les bibliothèques ci-dessus. Aucune dépendance Cargo à télécharger.

```bash
cargo test --locked --offline
cargo run --release --locked --offline
```

Depuis une machine de compilation croisée disposant de la cible Rust, de GCC AArch64 et des bibliothèques ARM64 dans son chemin de recherche, utiliser également

```bash
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
  cargo build --release --locked --offline --target aarch64-unknown-linux-gnu
```

## Contrôle qualité à rejouer

1. Fermer le jeu et le relancer. Vérifier le menu français en 800 × 480. Passer sur Quitter, revenir sur Commencer puis valider.
2. Maintenir ↑ une seconde. Les pieds du chat s'arrêtent au sud du bassin. Continuer à pousser sans traverser. Les jets bougent.
3. Partir environ 0,7 s vers la gauche puis remonter vers le banc. Vérifier le défilement et l'arrêt au banc. Tapoter D, revenir avec Maj + S, vérifier les quatre orientations.
4. Mettre en pause, reprendre à la même position puis quitter par le menu.

En développement, les appuis très courts pouvaient disparaître entre deux images. La boucle conserve désormais les pressions jusqu'au traitement des entrées. Après correction, le parcours a été rejoué à froid dans la fenêtre SDL sous Linux x86-64, écran X11 virtuel et rendu logiciel, via événements clavier XTest. Quatre pressions de D de 3 ms ont produit quatre déplacements observables. Les cinq tests Rust couvrent aussi les quatre approches de la fontaine, le glissement, le banc, le panneau, la limite de carte, les animations, la pause et la reprise. Binaire ARM64 compilé et contrôlé au format ELF. Aucun essai physique sur Raspberry Pi, aucune comparaison de performances.

## Ressources et choix technique

- `assets/walk.png` et `assets/courtyard.png` sont des copies exactes de `console-ciel/assets/art/character/walk.png` et `console-ciel/assets/art/town_ground/courtyard.png`. Les sprites de 49 × 49 sont lus sans lissage.
- `tools/export.gd` et `tools/atlas.gd` ont servi uniquement à extraire les éléments de la scène Godot et de son thème. Les fichiers fournis suffisent pour jouer et recompiler. Le menu est limité à ce parcours. Les textes et boutons sont précalculés. La fontaine reprend 24 images de l'animation Godot, à 12 images/s, suspendue hors champ. Les 93 formes statiques sont dans `assets/courtyard.txt`. Voir les crédits dans `assets/LICENSES.md`.
- Simulation à pas fixe de 60 Hz. Le rendu vise au maximum 30 images/s. Le zoom est de 0,68 et la caméra suit les pieds avec le décalage d'origine. Le point de départ est placé au sud de la fontaine pour cet essai.
- Aucun début de portage Rust trouvé. SDL2 et Bevy permettent de réutiliser les images et de tester la logique Rust. SDL2 permet en plus de rejouer directement les entrées dans une fenêtre Linux avec un rendu logiciel de secours, sans pile de rendu supplémentaire à valider sur le Pi. Le critère décisif a été de pouvoir recompiler hors ligne avec les seules bibliothèques système et la chaîne Rust.
- Méthodes consultées en lecture seule — [Game Loop](https://github.com/gamedev-skills/awesome-gamedev-agent-skills) pour rejouer après correction, [Council](https://github.com/0xNyk/council-of-high-intelligence) pour comparer les options, [Agency Agents](https://github.com/msitarzewski/agency-agents) pour séparer développement et contrôle qualité et [Chat on Steroids](https://github.com/totec448-spec/chat-on-steroids) pour la reprise.

## Point de reprise

**Objectif atteint** — Lancer, choisir Commencer, marcher avec Caramiel et contourner la fontaine. Les bâtiments et le panneau sont des décors à ce stade. Les PNJ, les véhicules et les changements de salle restent à porter.

**À porter ensuite** — Profils, sauvegarde locale, paramètres, manette, boutique sans tenues, missions et outils pédagogiques.

**Prochaine commande** — Sur le Pi, dans le dossier décompressé, exécuter `./console-ciel-arm64` et refaire le contrôle ci-dessus. Après validation, prochain petit jalon proposé — consulter le panneau des missions avec Espace puis le refermer, sans récompenses ni écriture de sauvegarde.
