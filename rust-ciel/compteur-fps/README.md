# Console CIEL · Compteur temporaire pour Raspberry Pi 4

Version autonome de Diagnostic HDMI (5cab0269), Raspberry Pi OS 64 bits
avec bureau. Extraire le dossier Compteur-FPS à côté du jeu habituel.
Ouvrir un terminal dans ce dossier.

- Pour reprendre les profils de test créés avec Essai_separe.sh, lancer `sh Lancer_FPS.sh --essai`.
- Pour jouer avec les profils Rust habituels, lancer `sh Lancer_FPS.sh`.

Le jeu enregistre normalement la progression dans le dossier choisi.
Le compteur ne crée ni journal ni préférence. Pour un essai totalement
vierge, utiliser `XDG_DATA_HOME="$HOME/ciel-test-fps" sh Lancer_FPS.sh`.
L'exécutable embarque les graphismes. Il requiert les mêmes bibliothèques
SDL2 et libpng 1.6 que Diagnostic HDMI. Sur Bookworm, les paquets sont
libsdl2-2.0-0 et libpng16-16. Sur Trixie, utiliser libpng16-16t64.

## Afficher et retirer le compteur

Le bandeau apparaît à chaque démarrage. Appuyer sur F3 ou toucher le
bandeau pour le masquer, puis toucher la même zone pour le retrouver.
Il est en haut à gauche à l’accueil, à droite en ville, au centre dans
les paramètres et au-dessus du titre des ateliers. Dans un atelier il
remplace temporairement le sous-titre. Le masquer pour lire celui-ci.

Pour revenir à la console habituelle, quitter et lancer le jeu d'origine.
On peut déplacer ou supprimer le dossier Compteur-FPS et le réextraire
à volonté. Les profils par défaut sont stockés en dehors de ce dossier.

## Lire les chiffres

Les valeurs portent sur la dernière fenêtre d’environ une seconde.

- **FPS** compte les images du jeu présentées par SDL par seconde. Une mise à jour du seul bandeau ne compte pas. La fréquence physique de la dalle peut différer.
- **Moy. ms** et **P95 ms** indiquent l’intervalle moyen entre présentations consécutives et le seuil que 95 % de ces intervalles ne dépassent pas. Une pause volontaire du rendu coupe la série. Un tiret indique un échantillon insuffisant.
- **Coût ms** indique le temps maximal d'une image dans cette fenêtre, de la lecture des entrées au retour de la présentation SDL, hors sommeil du limiteur. Il inclut le compteur. Utile à l'ouverture des portes et pendant les gestes isolés.
- **RAM Mio** correspond à la mémoire physique résidente du processus indiquée par VmRSS dans /proc/self/status. Elle inclut les pages partagées. La mémoire totale du Pi et la mémoire vidéo ne sont pas mesurées. En atelier, les unités restent les mêmes.

Maintenir une direction pendant quelques secondes pour observer la cible
de 30 FPS, soit environ 33,3 ms entre images. Comparer ensuite la première
entrée dans la boutique informatique et la suivante. Observer le coût lors
de l’ouverture du panneau de la tour. À l’arrêt, le jeu économise les
redessins. Les FPS peuvent baisser, voire afficher Repos dans un menu fixe.

## Recompiler depuis les sources du dépôt

Le dossier rust-ciel/compteur-fps est optionnel. Sa suppression laisse
la compilation standard intacte. Pour reconstruire le jeu de mesure depuis
rust-ciel, avec Python 3, Rust 1.85.1 et les bibliothèques natives installées,
utiliser un dossier temporaire vide.

```sh
essai=$(mktemp -d)
python3 compteur-fps/preparer.py "$essai/sources"
cd "$essai/sources"
cargo test --locked --offline
cargo build --release --locked --offline
```

Le script prépare une copie, vérifie les points d’insertion et y ajoute
uniquement le compteur. Aucun script de compilation requis sur la console
pour utiliser le ZIP. Les tests de performance sur Pi physique restent à faire.
