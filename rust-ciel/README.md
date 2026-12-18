# Console CIEL · Lanceur et Caramiel sur Raspberry Pi 4

Ce prototype Rust/SDL2 fonctionne hors ligne en 800 × 480. Il reprend la place des Tilleuls, sa fontaine, les collisions et les sprites de Caramiel. Les profils et les réglages sont propres à Rust. Le jeu ne lit ni ne modifie les sauvegardes Godot.

## Jouer sur Raspberry Pi 4

Utiliser Raspberry Pi OS **64 bits** avec bureau (Bookworm ou plus récent). Extraire le ZIP puis ouvrir un terminal dans `Console_CIEL_Rust/`.

```bash
chmod +x console-ciel-arm64
./console-ciel-arm64
```

Le binaire embarque ses ressources. Rust et Godot ne sont pas nécessaires pour jouer. Le ZIP de la première préversion GitHub `rust-prototype-e77a4f86` précède ce lot et ne contient pas encore les profils.

Si le lancement échoue, vérifier que `dpkg --print-architecture` affiche `arm64` et que `ldd ./console-ciel-arm64` trouve SDL2 ≥ 2.0.12, libpng 1.6, libgcc et la glibc. Les paquets graphiques sont `libsdl2-2.0-0` et `libpng16-16` sur Bookworm (`libpng16-16t64` sur Trixie). Une fois les bibliothèques présentes, le jeu fonctionne sans réseau. En cas de problème de pilote, essayer `SDL_RENDER_DRIVER=software ./console-ciel-arm64`.

## Accueil, Jeux, Profils et Paramètres

Le lanceur reprend la navigation du prototype Windows. **Jeux** lance Caramiel sur la place des Tilleuls. Seul le Ritz est accessible dans cette version ARM64. **Échap → Accueil** enregistre la position et revient au lanceur. La partie reste arrêtée dans les menus.

Sur un écran de 800 × 480, le premier démarrage utilise le plein écran sans bordure. **F11** ou **Paramètres → Affichage** permet de le modifier. Les menus se pilotent au toucher, à la souris ou au clavier.

- **Jeux** au premier lancement et **Profils → Créer un profil** ouvrent le même clavier AZERTY intégré. Aucun clavier système à installer. Le pseudo peut comporter 1 à 16 caractères, dont au moins une lettre ou un chiffre.
- Pour créer **Zoé**, toucher **Maj**, **z**, **o**, **é**, puis **Valider**. La rangée des accents se trouve juste au-dessus des commandes. **Maj** s’applique à la prochaine lettre. **Effacer** retire un caractère et **Retour** annule sans créer de profil. Au clavier physique, utiliser Entrée et Échap pour valider et annuler.
- Dans le menu ou la pause, ouvrir **Profils**. Choisir un autre joueur ou **Créer un profil**, puis **Jeux**. Le nom actif apparaît en haut à droite du lanceur et à gauche en jeu. Chaque joueur retrouve sa position et son orientation. Caramiel reste le seul personnage.
- Dans **Paramètres**, sélectionner **Réduire les animations** avec ↑ ou ↓ puis modifier avec ← ou →. Le réglage est enregistré immédiatement pour tous les profils. Avec **Oui**, les jets et Caramiel au repos restent fixes. La marche et le sprint restent animés.

| Action | Clavier |
| --- | --- |
| Choisir et valider | Flèches puis Entrée |
| Effacer un caractère, annuler ou revenir | Retour arrière, Échap |
| Marcher et sprinter | Flèches ou ZQSD, maintenir Maj pour accélérer |
| Mode fenêtré ou plein écran | F11 |
| Pause et reprise | Échap ou P |
| Fermer | Quitter puis Entrée, ou Échap au menu initial |

## Première visite du Ritz

Depuis la fontaine, rejoindre le passage piéton au nord-ouest, devant le Ritz. Appuyer sur **Espace** ou toucher le bouton **Entrer**. Monter à la réception, réserver gratuitement la 206 puis suivre le comptoir vers la gauche. Entrer dans le local informatique et rejoindre le poste de contrôle en haut.

Consulter les quatre indices, identifier la panne et choisir une intervention. Utiliser les boutons ou les flèches et Entrée. **Échap** quitte le diagnostic. **Rejouer** permet de recommencer sans annuler la réussite. Descendre pour revenir au hall, longer le mur du bas vers la droite et sortir sous le tapis central.

Le hall et ses obstacles proviennent du prototype Windows `7c2a6918`. Les deux états du local viennent de `hotel_visual.gd` dans une copie du projet Godot. Le parcours reprend `hotel_layout.gd`, `hotel_story_ui.gd` et le diagnostic de `hotel_service.gd`. Le chapitre 5 n’étant pas porté, la porte est ouverte dès le début. La réservation déclenche la panne. La visite s’arrête à la remise en service, sans les étages ni la suite du séjour.

## Sauvegardes locales

Les fichiers texte UTF-8 portent une signature et une version. Les profils v1 du lanceur AZERTY restent lisibles. Un séjour au Ritz utilise le format v3, incompatible avec l’ancien exécutable. Pour garder la possibilité de revenir à l’ancienne version, copier le dossier avant de jouer ou utiliser le dossier d’essai indiqué plus bas. Ils se trouvent dans `$XDG_DATA_HOME/console-ciel-rust/`, ou par défaut dans `~/.local/share/console-ciel-rust/`.

| Fichier | Contenu |
| --- | --- |
| `profil-<id>.ciel` | Identifiant aléatoire, pseudo, position, direction et progression au Ritz (pièce, réservation, indices, réparation) |
| `session.ciel` | Identifiant du dernier profil choisi |
| `display.ciel` | Mode d’affichage commun à la console |
| `settings.ciel` | Réduction des animations, commune à la console |

La position est enregistrée à la pause, avant de pouvoir changer de profil, et à la fermeture normale de la fenêtre. Les transitions du Ritz et chaque étape enregistrée du diagnostic déclenchent aussi une sauvegarde. Aucune écriture à chaque image. Avant d’éteindre le Pi, mettre en pause et quitter proprement. Une coupure brutale peut perdre les déplacements depuis le dernier enregistrement.

Une écriture passe par un fichier temporaire synchronisé, puis un renommage dans le même dossier. Le fichier précédent est conservé en `.bak`. Une version inconnue, un profil illisible ou une position impossible sont signalés et le fichier est conservé. Si la session est absente, sélectionner un profil. Si elle est invalide, la sélection reste temporaire. Si l’écriture échoue en jeu, Entrée réessaie, Échap reprend la partie et F10 permet de quitter en abandonnant les derniers déplacements.

Pour récupérer une copie, fermer le jeu, copier tout le dossier en lieu sûr et déplacer le fichier défectueux hors de ce dossier. S’il existe une copie `.bak` valide, la **copier** sous le nom original, sans le suffixe `.bak`, puis relancer. Ne jamais associer le fichier d’un joueur à l’identifiant d’un autre.

## Checklist sur le Pi

- [ ] Lancer hors ligne depuis le bureau et vérifier que le menu, les boutons et les indications sont visibles en 800 × 480.
- [ ] Sans clavier physique, ouvrir **Jeux**, écrire **Zoé**, annuler et vérifier que la liste est vide. Recommencer depuis **Profils**, valider et relancer. Vérifier les accents et l’absence de doubles frappes sur la dalle.
- [ ] Créer Alice, avancer jusqu’au bassin, le contourner, sprinter avec Maj et mettre en pause. Vérifier la réactivité et l’absence de traversée du bassin ou des bancs.
- [ ] Entrer au Ritz avec le bouton. Réserver la 206, quitter le diagnostic à mi-parcours et relancer. Vérifier les indices, terminer, rejouer, sortir puis rentrer avec Espace.
- [ ] Choisir **Accueil** depuis la pause, basculer deux fois avec F11 et vérifier les quatre rubriques du lanceur.
- [ ] Créer Bob depuis **Profils**, marcher ailleurs, activer **Réduire les animations** puis quitter.
- [ ] Relancer. Vérifier le nom et la position de Bob, puis sélectionner Alice et retrouver sa propre position. Vérifier que la fontaine reste fixe avec les deux profils.
- [ ] Rétablir les animations, reprendre le jeu et comparer la fluidité sur le même trajet. Vérifier aussi la reprise après une nouvelle fermeture.

Pour un essai sans toucher aux profils habituels, lancer `XDG_DATA_HOME="$HOME/ciel-essai" ./console-ciel-arm64` à chaque démarrage du test.

## Compiler et tester les sources

Depuis `rust-ciel/` ou le dossier `sources/` du paquet, avec Rust et Cargo 1.85.1, un éditeur de liens C et les bibliothèques ci-dessus. Il n’y a aucune dépendance Cargo à télécharger.

```bash
cargo fmt --check
cargo test --locked --offline
cargo run --release --locked --offline
```

En compilation croisée depuis Linux, préparer la cible Rust, GCC AArch64 et les bibliothèques ARM64. Adapter le nom de l’éditeur de liens et le chemin des bibliothèques au système de compilation.

```bash
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
  cargo build --release --locked --offline --target aarch64-unknown-linux-gnu
```

Le binaire est produit dans `target/aarch64-unknown-linux-gnu/release/console-ciel` par défaut. Les tests emploient des dossiers temporaires isolés. Les tests et le parcours au clavier ont été exécutés sous Linux x86-64 puis en ARM64 émulé avec QEMU (processeur Cortex-A72, fenêtre SDL sur écran X11 virtuel, rendu logiciel). Les appuis tactiles et leurs clics synthétiques ont été simulés dans SDL. **Le lancement, les performances et le tactile sur un Raspberry Pi physique restent à vérifier.**

## Ressources et suite

Les sprites et le sol reprennent `console-ciel/assets/art/character/walk.png` et `console-ciel/assets/art/town_ground/courtyard.png` de la référence Godot 4.6.3, commit `e705bb06`. Les 93 formes de collision, le zoom de 0,68 et la suspension de l’animation de l’eau hors champ sont conservés. Le rendu est plafonné à 30 images/s et la simulation utilise un pas de 1/60 s.

Les outils dans `tools/` servent uniquement à préparer les ressources. `menu_atlas.gd` précalcule les glyphes et les panneaux du thème Brume. Aucun générateur n’est requis pour compiler ou jouer. Voir [les crédits](assets/LICENSES.md).

Ordre proposé pour les prochains lots, après validation sur le Pi :

1. Missions et récompenses enregistrées par profil, sans double attribution.
2. Boutique sans tenues, avec points et achats propres à chaque profil.
3. Outils pédagogiques CIEL, en reprenant les exercices et leur progression.
