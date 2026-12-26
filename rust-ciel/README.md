# Console CIEL · Lanceur et Caramiel sur Raspberry Pi 4

Ce prototype Rust/SDL2 fonctionne hors ligne en 800 × 480. Il reprend la place des Tilleuls, sa fontaine, les collisions et les sprites de Caramiel. Les profils et les réglages sont propres à Rust. Le jeu ne lit ni ne modifie les sauvegardes Godot.

## Jouer sur Raspberry Pi 4

Utiliser Raspberry Pi OS **64 bits** avec bureau (Bookworm ou plus récent). Extraire le ZIP puis ouvrir un terminal dans `Console_CIEL_Rust/`.

```bash
sh Essai_separe.sh  # profils de comparaison dans ~/ciel-essai-tactile/
# Pour utiliser les profils habituels après sauvegarde du dossier
sh Lancer_Console_CIEL.sh
```

Le binaire embarque ses ressources. Rust et Godot ne sont pas nécessaires pour jouer. Le ZIP de la première préversion GitHub `rust-prototype-e77a4f86` précède ce lot et ne contient pas encore les profils.

Si le lancement échoue, vérifier que `dpkg --print-architecture` affiche `arm64` et que `ldd ./console-ciel-arm64` trouve SDL2 ≥ 2.0.12, libpng 1.6, libgcc et la glibc. Les paquets graphiques sont `libsdl2-2.0-0` et `libpng16-16` sur Bookworm (`libpng16-16t64` sur Trixie). Une fois les bibliothèques présentes, le jeu fonctionne sans réseau. En cas de problème de pilote, essayer `SDL_RENDER_DRIVER=software ./console-ciel-arm64`.

## Mode tactile
Ouvre Paramètres → Commandes et touche Mode tactile pour l’activer.
Touche Taille et Opacité pour faire défiler les trois valeurs. Joystick
et ABXY masque ou affiche les commandes sans couper le toucher direct.
Ces réglages locaux restent dans tactile.ciel pour les prochains lancements.

Déplace le pouce sur le joystick ou glisse sur un espace libre de la
carte. Maintiens X avec un autre doigt pour courir. Relâche pour arrêter.
A agit à proximité. B ouvre la pause. Y affiche le plan ou l’aide.
Tu peux aussi toucher une porte, le personnage ou le poste à portée.
Le bandeau d’action reste utilisable. Les commandes de jeu disparaissent
dans les menus, les enquêtes, les claviers et les ateliers.

Pour déplacer une pièce ou un câble, touche la source puis la destination,
ou glisse de l’une à l’autre. Un dépôt ne valide jamais le diagnostic.
Utilise le clavier AZERTY des profils et de l’éditeur HTML. Maintiens
Effacer une demi-seconde pour répéter la suppression.

Un nouveau lancement commence avec les commandes virtuelles désactivées en l’absence de préférence. Le fichier optionnel versionné est commun aux profils de la machine. Les anciens profils et journaux gardent leur format. Les anciennes données de test restent dans `~/ciel-essai-enquetes/`.

## Jouer, Enquêtes, Profil, Paramètres et Boutique

La dernière partie indique le lieu enregistré et la progression du profil actif. Sélectionner **Où sont les ateliers ? → Mes badges** ou F1 puis → pour voir les 13 badges. Les flèches ou la croix changent la sélection, Entrée ou A confirme, Échap ou B revient. Le bouton d’alimentation quitte. La pause garde ses cinq raccourcis.

| Dossier | Lieu | Intervention |
|---|---|---|
| La tour silencieuse | Boutique informatique | Comparer les tests, remplacer le kit RAM et contrôler le démarrage |
| La salle déconnectée | Boutique réseau | Rebrasser le réseau local, relier le switch au routeur, vérifier les trois postes |
| Un titre introuvable | Studio web | Corriger les deux balises du titre, ajuster la couleur CSS et vérifier le contraste sur blanc |
| Le poste de City CIEL | Lycée Louise Michel | Corriger le plan IPv4 du poste, tracer la liaison et tester le ping |

Choisir un profil puis un dossier. Le niveau **Guidé** demande deux mesures et signale une anomalie en orange. **Expert** exige les trois mesures sans ce signal. La sélection du niveau place Caramiel devant le poste de la salle. Toucher **Examiner** ou utiliser A. Sélectionner le relevé suspect puis isoler la panne. Le bouton Indice ou Y fournit une aide. La réussite de l’atelier permet de tester et signer le rapport. Une ancienne réussite en jeu libre ne suffit pas. Le journal conserve les indices, le diagnostic et la réparation validée. Pour reprendre après fermeture, rouvrir le dossier via **Enquêtes**. Les gestes intermédiaires, le câble du routeur et le curseur de contraste sont réinitialisés à la reprise de leur étape.

Chaque dossier classé donne une médaille unique. La **Boutique** propose trois fonds. Lagon est inclus, Crépuscule demande un badge et Aurore une enquête. Aucun paiement, aucune tenue. Les simulations réseau sont locales. Le mini-éditeur affiche un aperçu sans exécuter de script. La correction CSS est limitée à la couleur du titre sur fond blanc.

**Paramètres** permet de tester la manette et les commandes, de lire les gestes, de régler l’affichage et les animations, d’activer le son de confirmation existant et de créer une copie locale du profil et de son journal. Le son est désactivé au départ. En l’absence de sortie audio, le jeu continue en silence.

### Utilisation du lanceur

Le ZIP tiloloti comprend le compteur désactivable avec F3 ou au toucher. Le dossier [compteur-fps](compteur-fps/) reste amovible dans le dépôt. La compilation Cargo standard l’omet. Pour le réintégrer, lancer `python3 compteur-fps/preparer.py /tmp/ciel-avec-mesures` avec une destination neuve, puis compiler dans ce dossier. Les ZIP de jeu ne requièrent pas les sources pour démarrer.

Voir [le guide des commandes](COMMANDES.md) pour le test des boutons et la configuration facultative des axes. GPIO désactivé par défaut.

Le grand bouton **Reprendre** ouvre la dernière position enregistrée. Sans profil actif, il propose de créer ou de choisir un profil. **Jouer** donne le même accès au clavier. Le compteur regroupe les huit ateliers des boutiques, les trois postes de City CIEL et les deux exercices du studio. Le câblage de la porte reste indépendant.

Sur l’accueil, **Où sont les ateliers ?** ou **F1** indique les directions depuis la fontaine et le détail des validations par lieu. Toucher **Retour** ou appuyer sur Échap pour fermer l’aide. Le bouton Plan situe les boutiques CIEL, le lycée, le Ritz et Sudo Hack. **Échap → Accueil** enregistre la position et revient au lanceur. La partie reste arrêtée dans les menus.

Sur un écran de 800 × 480, le premier démarrage utilise le plein écran sans bordure. **F11** ou **Paramètres → Affichage** permet de le modifier. Les menus se pilotent au toucher, à la souris ou au clavier.

- **Jouer** au premier lancement et **Profil → Créer un profil** ouvrent le même clavier AZERTY intégré. Aucun clavier système à installer. Le pseudo peut comporter 1 à 16 caractères, dont au moins une lettre ou un chiffre.
- Pour créer **Zoé**, toucher **Maj**, **z**, **o**, **é**, puis **Valider**. La rangée des accents se trouve juste au-dessus des commandes. **Maj** s’applique à la prochaine lettre. **Effacer** retire un caractère et **Retour** annule sans créer de profil. Au clavier physique, utiliser Entrée et Échap pour valider et annuler.
- Dans le menu ou la pause, ouvrir **Profil**. Choisir un autre joueur ou **Créer un profil**, puis **Jouer**. Le nom actif apparaît en haut à droite du lanceur et à gauche en jeu. Chaque joueur retrouve sa position et son orientation. Caramiel reste le seul personnage jouable.
- Dans **Paramètres**, sélectionner **Réduire les animations** avec ↑ ou ↓ puis modifier avec Entrée ou ← →. Au tactile, toucher le réglage pour le changer. Le réglage est enregistré immédiatement pour tous les profils. Avec **Oui**, les jets et Caramiel au repos restent fixes. La marche et le sprint restent animés.

| Action | Clavier |
| --- | --- |
| Choisir et valider | Flèches puis Entrée |
| Effacer un caractère, annuler ou revenir | Retour arrière, Échap |
| Marcher et sprinter | Flèches ou ZQSD, maintenir Maj pour accélérer |
| Mode fenêtré ou plein écran | F11 |
| Pause et reprise | Échap ou P |
| Fermer | Quitter puis Entrée, ou Échap au menu initial |

**Tactile.** Pose le doigt dans la zone de jeu sous les commandes et glisse pour marcher. Relâche pour arrêter. Un appui sur le bouton d’action suffit pour entrer ou interagir.

**Manette SDL2.** Utilise la croix ou le stick gauche pour naviguer, A pour confirmer, B pour revenir, Y pour l’aide, Start pour la pause et une gâchette haute pour sprinter. Le stick droit déplace un pointeur jaune. A clique à cet endroit, y compris sur le clavier AZERTY. Une direction à la croix ou au stick gauche masque le pointeur.

**Performance.** Activé par défaut, ce mode anime uniquement les jets à six images par seconde au lieu de douze. Le réglage de réduction des animations reste prioritaire. La simulation et la marche gardent leur cadence. Les fonds des trois boutiques et du studio sont préparés en 896 × 589, ceux de dix commerces en 952 × 626. Pour les régénérer hors jeu avec ImageMagick, exécuter `sh tools/bake-floors.sh`.

## Ville et activités

**Plan de la ville.** Touche la mini-carte, appuie sur F1 ou utilise Y ou Select en ville. Le jeu se met en pause. Le point rouge indique Caramiel, les repères jaunes les cinq lieux avec ateliers et les points blancs les autres entrées. Touche un repère ou parcours les lieux avec les flèches ou la croix. Utilise **Zoom × 2**, Entrée ou A pour examiner le quartier. **Ma position** recentre le plan sur Caramiel. Quitter, Échap ou B reprend la partie.

**Quartiers.** Depuis la fontaine, va vers l’ouest pour les boutiques CIEL et le marché, vers le nord pour le lycée Louise Michel et vers le nord-est pour le studio web et les villas. La mairie et les lieux culturels se trouvent au sud. Les villas sont un décor. Les coordonnées des portes et des obstacles restent celles de l’édition tactile.

Le générateur graphique se lance depuis `rust-ciel/` avec `node tools/ville.mjs`. Il relit les coordonnées et le découpage de l’atlas pour produire le sol, les façades, les accessoires et le plan. Les PNG sont intégrés dans le binaire Rust. Node.js sert uniquement à régénérer les dessins.

**18 entrées sur la carte.** Approcher une porte, toucher Entrer ou appuyer sur Espace. Les sorties ramènent sur le trottoir. Les dix commerces et lieux publics de quartier sont visitables, ainsi que le hall du Ritz, le bâtiment A, le hall Sudo Hack, le lycée, la maison du web designer et les trois boutiques. L’internat reste en travaux. Une ancienne partie dans le local du Ritz peut ressortir par le bas. La réservation et le diagnostic du Ritz restent archivés.

Les boutiques se trouvent sur le côté sud du bâtiment A, à l’ouest de la fontaine. Les boutiques disposent de deux postes, avec un troisième en informatique et en réseau. Utiliser Espace, puis les boutons ou les flèches et Entrée. Échap quitte un exercice. Après la correction, Rejouer conserve la validation.

| Lieu | Poste gauche | Poste droit |
| --- | --- | --- |
| Informatique | Remplacer deux barrettes et vérifier les 16 Go | Remplacer le SSD et démarrer sur le disque de 1 To |
| Serveurs | Isoler et remplacer le disque en panne puis tester la baie | Restaurer une copie isolée puis contrôler son contenu simulé |
| Réseau | Déplacer le cordon du PC sur le switch Ethernet | Relier PC et serveur au même VLAN |
| Studio web, au nord-est | Corriger le titre avec Nora | Réparer le lien vers la section Projets |

**Maintenance au centre de la boutique Réseau.** Repère la fiche libre, reconnecte le PC sur le réseau Atelier, demande un bail DHCP et réalise un ping simulé. Le voyant et l’adresse du PC changent selon le raccordement. Touche de nouveau la fiche pour la retirer. Aucun accès au réseau réel. Chaque mission donne un badge unique. Le compteur de 13 badges est calculé à partir des réussites du profil, y compris les anciennes. Aucun doublon au rejeu.

**Écran noir au centre de la boutique informatique.** Repère la sortie de la tour et l’entrée du moniteur. Touche la prise occupée pour retirer la fiche, puis la nouvelle prise. Règle la source, observe le signal et valide avec Tester l’affichage. La réussite est enregistrée pour le profil actif.

**Tour éteinte.** Le vendeur fournit les pièces. Touche la fiche à gauche, puis le panneau. Libère les deux loquets de chaque barrette et dépose chaque ancienne pièce sur le tapis. Ouvre le kit, sélectionne une pièce puis touche son emplacement. Compare le repère orange de l’encoche et du support. Utilise Retourner si nécessaire. Appuie aux deux extrémités, vérifie les loquets, remets le panneau, rebranche et démarre avec ON. Au clavier, déplace le cadre jaune avec les flèches et confirme avec Entrée. Pour le SSD, touche Visser avant le contrôle de fixation. Les sauvegardes du PC en réparation et la restauration du SSD sont simulées.

**Studio web.** Touche le code pour déplacer le curseur, puis utilise Effacer et le clavier AZERTY ou le clavier physique. Tester ou Entrée actualise l’aperçu. Le mini-éditeur accepte un titre ou un lien simple sur deux lignes (55 caractères). Le rendu local ne lance aucun script et ne suit aucune URL. Le niveau du titre et la cible du lien sont vérifiés en Rust.

**Louise Michel.** Au nord de la fontaine, rejoindre la surveillante de l’accueil. Accepter le trajet ou choisir Rien. La porte à gauche du couloir revient à l’accueil. En haut se trouvent BAC PRO CIEL, 2TNE et BTS FED. En bas se trouvent la salle de réunion et la salle cyber. Examiner les postes et le matériel. Dans BAC PRO CIEL, la porte de gauche mène au tableau et aux trois configurations de City CIEL (IPv4, IPv6, routage). Dans la salle cyber, la porte de droite mène au couloir sécurisé et au câblage. La sortie du bas revient à l’accueil.

### Origine et limites

- Ce lot prolonge Ville `39319918`, issu de la base ARM64 `5c054f1c`. L’accueil, le bâtiment A et le hall Sudo Hack reprennent les rendus et obstacles Rust de `7c2a6918`. Le hall du Ritz reste celui de la base ARM64.
- Aucun lancement de Godot. Les autres salles sont composées à partir de `school_layout.gd`, `school_ateliers.gd` et du mobilier WebP d’origine dans `assets/art/school_realism`. Les sols, éclairages, portes et l’animation d’accompagnement sont redessinés en 2D. Les seuils en retrait sont simplifiés. Le modèle de PNJ est celui du chat.
- Le couloir compact de Godot ne proposait plus que l’atelier 1 et la sortie. Les accès 2, 3 et 5 reprennent les abscisses des points de retour. La porte cyber (4) a été replacée au sud, faute de coordonnées actives dans ce couloir. Les textes sont adaptés au petit écran. Les configurations du laboratoire reprennent les valeurs du catalogue avec des champs à choix cycliques. Il faut ensuite tracer un trajet via le switch local ou la passerelle, choisir la destination et obtenir une réponse au ping simulé. L’économie de points et les prérequis du scénario hôtel ne sont pas portés.
- Les trois boutiques et les intérieurs des dix façades décoratives sont des ajouts. Les salles de visite libre ne lancent pas les anciens chapitres ni les épreuves Sudo Hack. Le fichier `tools/rooms.mjs` sert uniquement à préparer les décors depuis le dépôt avec Node et ImageMagick. Toutes les images requises par le jeu et la compilation sont incluses.

## Sauvegardes locales

Les fichiers de profil gardent leur format. Un journal distinct `journal-<id>.ciel` commence par `CIEL JOURNAL 1`. Une ligne contient le fond, les masques de médailles et de difficulté puis les quatre états d’enquête. Bits 0 à 2 pour les relevés, bit 3 pour le diagnostic, bit 4 pour la réparation. Un journal invalide est préservé. Le choix du son est commun dans `audio.ciel`. Les fichiers manuels `copie-*.txt` regroupent le profil et le journal disponible. Ils ne sont jamais chargés automatiquement. Pour conserver une copie restaurable, sauvegarder tout le dossier de données jeu fermé.

Le mode d’essai utilise un nouveau dossier indépendant de celui de tiloloti 7c173405.

**La première validation du dépannage RJ45 passe le profil en v7. Les anciennes versions ne peuvent pas relire ce profil.** Le bit 15 du champ progress indique ce badge. Le chargement seul ne convertit aucun profil.

Les fichiers texte UTF-8 portent une signature et une version. Les profils AZERTY v1, Ritz v3 et Ville v4 restent lisibles, validations comprises. **Après la réussite HDMI, le profil est en v6. Fluidité ne relit pas la v6. Utiliser Essai_separe.sh pour comparer les versions sans modifier le dossier habituel.** La v5 est utilisée dans le studio ou dès la validation d’un exercice web. Ville ne peut pas lire un profil v5. Une ancienne position sous le nouveau bâtiment est replacée devant sa porte. Pour garder la possibilité de revenir à l’ancienne version, copier le dossier avant de jouer ou utiliser le dossier d’essai indiqué plus bas. Ils se trouvent dans `$XDG_DATA_HOME/console-ciel-rust/`, ou par défaut dans `~/.local/share/console-ciel-rust/`.

| Fichier | Contenu |
| --- | --- |
| `profil-<id>.ciel` | Identifiant aléatoire, pseudo, position, direction et pièce, validations CIEL, fils connectés et historique Ritz |
| `performance.ciel` | Animation allégée des jets |
| `session.ciel` | Identifiant du dernier profil choisi |
| `display.ciel` | Mode d’affichage commun à la console |
| `settings.ciel` | Réduction des animations, commune à la console |

La position est enregistrée à la pause, avant de pouvoir changer de profil, et à la fermeture normale de la fenêtre. Les transitions, les fils de la porte et chaque mission réussie sont enregistrés. Une tentative non terminée reprend au début de l’exercice. Aucune écriture à chaque image. Avant d’éteindre le Pi, mettre en pause et quitter proprement. Une coupure brutale peut perdre les déplacements depuis le dernier enregistrement.

Une écriture passe par un fichier temporaire synchronisé, puis un renommage dans le même dossier. Le fichier précédent est conservé en `.bak`. Une version inconnue, un profil illisible ou une position impossible sont signalés et le fichier est conservé. Si la session est absente, sélectionner un profil. Si elle est invalide, la sélection reste temporaire. Si l’écriture échoue en jeu, Entrée réessaie, Échap reprend la partie et F10 permet de quitter en abandonnant les derniers déplacements.

Pour récupérer une copie, fermer le jeu, copier tout le dossier en lieu sûr et déplacer le fichier défectueux hors de ce dossier. S’il existe une copie `.bak` valide, la **copier** sous le nom original, sans le suffixe `.bak`, puis relancer. Ne jamais associer le fichier d’un joueur à l’identifiant d’un autre.

## Checklist sur le Pi

- [ ] Lancer hors ligne depuis le bureau et vérifier que le menu, les boutons et les indications sont visibles en 800 × 480.
- [ ] Sans clavier physique, ouvrir **Jouer**, écrire **Zoé**, annuler et vérifier que la liste est vide. Recommencer depuis **Profil**, valider et relancer. Vérifier les accents et l’absence de doubles frappes sur la dalle.
- [ ] Créer Alice, avancer jusqu’au bassin, le contourner, sprinter avec Maj et mettre en pause. Vérifier la réactivité et l’absence de traversée du bassin ou des bancs.
- [ ] Essayer la RAM à l’envers puis rectifier. Vérifier la lisibilité des loquets et du diagnostic. Rejouer.
- [ ] Au studio, tester une mauvaise fermeture puis corriger le titre. Vérifier après redémarrage que seule la bonne partie a reçu la validation.
- [ ] Entrer au Ritz avec le bouton. Ressortir et vérifier le retour devant la porte. Terminer une mission, la rejouer, puis essayer le trajet vers les ateliers et le laboratoire.
- [ ] Choisir **Accueil** depuis la pause, basculer deux fois avec F11 et vérifier les quatre rubriques du lanceur.
- [ ] Créer Bob depuis **Profil**, marcher ailleurs, activer **Réduire les animations** puis quitter.
- [ ] Relancer. Vérifier le nom et la position de Bob, puis sélectionner Alice et retrouver sa propre position. Vérifier que la fontaine reste fixe avec les deux profils.
- [ ] Rétablir les animations, reprendre le jeu et comparer la fluidité sur le même trajet. Vérifier aussi la reprise après une nouvelle fermeture.

Pour un essai sans toucher aux profils habituels, lancer `XDG_DATA_HOME="$HOME/ciel-essai" ./console-ciel-arm64` à chaque démarrage du test.

## Contrôle de deux minutes sur la console

Partir d’un profil situé sur la place. Pour comparer à Fluidité, refaire le même trajet dans les deux versions, à résolution et réglages identiques. Les commandes suivantes utilisent des profils d’essai indépendants du dossier habituel.

```bash
XDG_DATA_HOME="$HOME/ciel-essai" ./console-ciel-arm64
```

- **0 à 20 s** — Ouvrir l’aide, vérifier les réglages, puis reprendre la partie.
- **20 à 55 s** — Longer la fontaine dans les deux sens et sprinter vers la gauche. Observer la régularité des déplacements et le glissement contre les obstacles.
- **55 à 80 s** — À la façade sud du bâtiment A, entrer dans la boutique informatique à gauche. Ressortir puis entrer à nouveau, en comparant les deux passages.
- **80 à 105 s** — Au poste de gauche, ouvrir l’atelier RAM. Débrancher, ouvrir le panneau et toucher les loquets. Vérifier la réactivité et la précision des appuis.
- **105 à 120 s** — Quitter l’atelier, revenir à l’accueil par la pause, puis vérifier le profil et les réglages après relance.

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

Le binaire est produit dans `target/aarch64-unknown-linux-gnu/release/console-ciel` par défaut. Les tests emploient des dossiers temporaires isolés. Les tests automatisés ont été exécutés sous Linux x86-64 et en ARM64 émulé avec QEMU (processeur Cortex-A72, fenêtre SDL sur écran X11 virtuel, rendu logiciel). Les appuis tactiles et leurs clics synthétiques ont été simulés dans SDL. **Le lancement, les performances et le tactile sur un Raspberry Pi physique restent à vérifier.**

### Rejouer les mesures Linux

Pour reproduire les mesures sur un bureau X11 à 800 × 480, préparer le projet du commit `37655e7e` avec son compteur dans `../reference`. Utiliser Python 3, Rust et les bibliothèques de compilation indiquées plus haut. Depuis les nouvelles sources, utiliser le même script pour les trois séries, sans déplacer la fenêtre. La dernière série ajoute les commandes à l’écran, avec les mêmes mouvements scriptés.

```bash
lot=$(mktemp -d)
python3 compteur-fps/preparer.py "$lot/commun"
python3 tools/measure.py ../reference avant.csv
python3 tools/measure.py "$lot/commun" apres.csv
python3 tools/measure.py "$lot/commun" tactile.csv --touch
```

Le script instrumente une copie temporaire de la boucle, force le rendu logiciel SDL et crée des profils de test séparés. Les scénarios partent de positions connues et utilisent les actions Rust et de vrais appels de présentation SDL. La compilation normale ne dépend ni de ce script ni de Python.

## Ressources et suite

Les sprites et le sol reprennent `console-ciel/assets/art/character/walk.png` et `console-ciel/assets/art/town_ground/courtyard.png` de la référence Godot 4.6.3, commit `e705bb06`. Une collision a été ajoutée pour le studio. Les 93 formes de collision initiales, le zoom de 0,68 et la suspension de l’animation de l’eau hors champ sont conservés. Le rendu vise 30 images/s et la simulation utilise un pas de 1/60 s. La ville ne redimensionne que la partie visible du sol, avec une marge de filtrage. À l’arrêt, le rendu suit les changements de sprite, de jet d’eau et d’interface. Les mouvements de souris seuls ne déclenchent plus de dessin.

En ville, seule la dernière petite salle reste disponible pour une nouvelle entrée. La limite est de 1 288 000 pixels, soit 4,91 Mio de données RGBA brutes, hors surcoût éventuel du pilote. Un autre intérieur ou le retour au lanceur libère cette texture. Le décodage PNG peut commencer à 215 unités de la porte des quatorze petits intérieurs, avant la zone d’action de 110 unités. Un transfert SDL anticipé est possible quand le PNG est prêt et qu’il reste au moins la moitié du budget d’image. Si la préparation est inachevée, l’entrée attend la fin du décodage. Le tampon temporaire peut coexister avec la texture pendant son transfert. Le mode Performance dispose de son propre fichier et le diagnostic HDMI utilise la version 6 du profil.

Les scènes Blender 4.3.2 et leurs rendus PNG sont dans `assets/ateliers/`. Le fichier `tour.blend` regroupe le décor et les pièces de l’atlas manipulées par Rust. Les scènes `facade.blend` et `studio.blend` contiennent la maison et les postes. Pour reproduire ces ressources dans un dossier de travail, utiliser `blender -b -t 4 --python tools/ateliers.py -- sortie-ateliers`. Le jeu utilise les PNG intégrés au binaire.

Les outils de création dans `tools/` servent uniquement à préparer les ressources. `menu_atlas.gd` précalcule les glyphes et les panneaux du thème Brume. Aucun générateur n’est requis pour compiler ou jouer. Voir [les crédits](assets/LICENSES.md).

En rendu logiciel SDL compatible, le sol utilise une seule zone rééchantillonnée de 1020 × 510 pixels, soit 1,98 Mio de pixels, réutilisable autour de la caméra en ville et au retour d’un bâtiment. Le rendu accéléré et les bords non alignés conservent le chemin de dessin direct. Les sprites de Caramiel et des éléments interactifs sont dessinés séparément. Le fond illustré et les icônes proviennent de `tools/launcher.svg`. Le son de confirmation est une copie de la ressource locale `console-ciel/assets/audio/confirm.wav`.

## Windows 10 et 11 x64

Voir [README-Windows.txt](README-Windows.txt) pour le lancement et les profils. Windows utilise le même `src/`, les mêmes données et le même compteur optionnel que Linux. Le rendu logique reste en 800 × 480. SDL2 garde les proportions et gère le DPI par écran. Le pilote GPIO/SPI est exclu à la compilation Windows. Les anciens profils Windows v2 des quatre intérieurs sont conservés à la lecture puis réenregistrés au format commun au prochain changement, avec une copie .bak. La RAM du compteur est la mémoire résidente du processus, via le working set sous Windows et VmRSS sous Linux.

Pour une compilation croisée depuis Linux, utiliser Rust 1.85.1 avec la cible x86_64-pc-windows-gnu, MinGW-w64, les bibliothèques d’importation de SDL2 et les archives statiques MinGW x64 libpng16 et zlib. Fournir SDL_LIB et PNG_LIB, les chemins absolus des deux dossiers lib. Créer le dossier temporaire **une seule fois**, puis compiler les deux cibles depuis ce même dossier. Avec les bibliothèques utilisées pour cette édition, l’éditeur de liens MinGW nécessite aussi libssp.

```bash
lot=$(mktemp -d)
python3 compteur-fps/preparer.py "$lot/commun"
cd "$lot/commun"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc-posix
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-Lnative=$SDL_LIB -Lnative=$PNG_LIB -C link-arg=-lssp -C link-arg=-ladvapi32 -C link-arg=-lmsvcrt"
cargo build --release --locked --offline --target x86_64-pc-windows-gnu
```

Distribuer console-ciel.exe avec la DLL x64 de SDL2 correspondant à la bibliothèque d’importation, commandes.ini et les licences. Les compilations sans compteur peuvent se faire directement dans rust-ciel. Garder les sorties de compilation séparées entre le projet de base et sa variante instrumentée.
