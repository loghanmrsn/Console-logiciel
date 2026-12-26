# Console Logiciel

**Raspberry Pi 0.44.0 · Windows 0.40.0** — Une enquête éducative et une bibliothèque de jeux, utilisables hors ligne au clavier ou à la manette.

## Télécharger pour Windows

**[Télécharger Console CIEL pour Windows 64 bits](https://github.com/loghanmrsn/Console-logiciel/raw/refs/heads/main/console-ciel/builds/Console_CIEL_Windows_x86_64_compact_0.40.0.zip)**

1. Télécharger le ZIP et choisir **Extraire tout**.
2. Ouvrir le dossier extrait.
3. Double-cliquer sur **Console_CIEL.exe**.

Godot n’a pas besoin d’être installé pour jouer.

## Télécharger pour Raspberry Pi

**[Télécharger Console CIEL pour Raspberry Pi ARM64](https://github.com/loghanmrsn/Console-logiciel/raw/refs/heads/main/console-ciel/builds/Console_CIEL_Raspberry_Pi_ARM64_0.44.0.zip)**

[Réglages de performance du Raspberry Pi 4B 8 Go](console-ciel/docs/debridage-raspberry-pi-4b-8go/README.md)

Cette version est prévue pour un **Raspberry Pi 4 avec Raspberry Pi OS 64 bits et bureau**.

1. Télécharger et extraire tout le ZIP.
2. Ouvrir un terminal dans le dossier extrait.
3. Lancer le logiciel :

```bash
bash ./Lancer_Console_CIEL.sh
```

Pour ajouter un raccourci au menu du bureau : `bash ./Installer_raccourci.sh`. Godot n’a pas besoin d’être installé. Ce paquet ARM64 est destiné au Raspberry Pi ; il ne convient pas aux PC Linux x86_64.

## Version Rust (prototype)

### Tiloloti · Édition tactile

**[Télécharger pour Windows 10 et 11 x64](https://github.com/loghanmrsn/Console-logiciel/releases/download/rust-tactile-547c33a6/Tiloloti-Tactile-Windows-x64.zip)** · **[Télécharger pour Raspberry Pi 4 ARM64](https://github.com/loghanmrsn/Console-logiciel/releases/download/rust-tactile-547c33a6/Tiloloti-Tactile-Pi4-ARM64.zip)**

Extrayez tout le ZIP, puis lancez le jeu hors ligne.

- **Windows** — Ouvrez le dossier `Tiloloti` et double-cliquez sur `Tiloloti.exe`.
- **Raspberry Pi OS 64 bits avec bureau** — Dans `Console_CIEL_Rust`, lancez `sh Lancer_Console_CIEL.sh` ou `sh Essai_separe.sh` pour utiliser des profils de test séparés.

Dans **Paramètres → Commandes**, activez **Mode tactile**. Réglez la taille et l’opacité du joystick et des boutons **A, B, X, Y**, ou masquez-les pour jouer par gestes. Touchez les portes et les personnages à proximité. Dans les ateliers, faites glisser une pièce ou touchez-la puis choisissez sa destination.

[Notes de version et empreintes SHA-256](https://github.com/loghanmrsn/Console-logiciel/releases/tag/rust-tactile-547c33a6) · [Guide de cette édition](https://github.com/loghanmrsn/Console-logiciel/blob/547c33a6eaa6d03b3bb7a7530013b1c41d4f0d10/rust-ciel/README.md)

Les deux versions ont été testées en émulation sous QEMU et Wine. Les essais sur Pi 4 physique, dalle tactile et Windows natif restent à faire.

### Versions Rust précédentes

**[Télécharger le ZIP pour Raspberry Pi ARM64](https://github.com/loghanmrsn/Console-logiciel/releases/download/rust-ateliers-arm64-c13dfb8a/Console-CIEL-Rust-Ateliers-ARM64-c13dfb8a.zip)** · [Guide du prototype Rust](https://github.com/loghanmrsn/Console-logiciel/blob/rust-caramiel-e705bb06/rust-ciel/README.md)

Explorez la place des Tilleuls avec Caramiel, indépendamment de Godot et de ses sauvegardes. Ce ZIP est réservé au **Raspberry Pi 4 sous Raspberry Pi OS 64 bits avec bureau**. Après extraction, suivez `Console_CIEL_Rust/DEMARRER.txt`. L’essai sur un Raspberry Pi physique reste à faire.

**[Télécharger la version avec compteur FPS et RAM pour Raspberry Pi ARM64](https://github.com/loghanmrsn/Console-logiciel/releases/download/rust-fps-7253d5cd/Console-CIEL-Compteur-FPS-ARM64-7253d5cd.zip)** · [Guide du compteur](https://github.com/loghanmrsn/Console-logiciel/blob/7253d5cdcb4eb09e2640c3b2569e4af9c474c6ec/rust-ciel/compteur-fps/README.md)

Extrayez le ZIP à côté du jeu habituel. Dans le dossier `Compteur-FPS`, lancez `sh Lancer_FPS.sh --essai` pour utiliser les profils de test. Appuyez sur **F3** ou touchez le bandeau pour afficher ou masquer les mesures. Version testée sous QEMU ARM64. Essai sur Pi physique à faire.

## Présentation du logiciel

Console CIEL permet d’apprendre en explorant un atelier, une salle réseau et un espace consacré au code et un laboratoire réseau. Le joueur résout des pannes simulées, gagne des points et personnalise son profil. Tout fonctionne localement, sans compte en ligne ni paiement réel.

![Accueil de Console CIEL : enquête à gauche, bibliothèque à droite et navigation en bas.](console-ciel/docs/screenshots/chapitre_3_0.7.0/home_three_chapters.png)

Sur Raspberry Pi, la console utilise le rendu Compatibility de Godot en 2D. Le joueur, le bus et les trajets au lycée utilisent des sprites. Les parcours 3D et le dressing sont en pause. Le rendu est plafonné à 30 images/s.

**Caramiel dans les sources en cours de développement**

Le chat caramel au chapeau violet est le seul personnage jouable. Il est gratuit et déjà équipé. Les PNJ partagent son apparence et gardent leurs propres dialogues et missions. Les téléchargements ci-dessus correspondent encore aux versions publiées.

[Caramiel au lycée](console-ciel/docs/screenshots/caramiel/caramiel.png) · [En ville](console-ciel/docs/screenshots/caramiel/ville.png) · [Boutique](console-ciel/docs/screenshots/caramiel/boutique.png) · [Planche des variantes réservées au développement](console-ciel/docs/screenshots/caramiel/variantes.png)

### L’enquête éducative

L’enquête comprend **cinq chapitres et treize missions** :

| Chapitre | Missions |
|---|---|
| **1 — Atelier et bureau** | Rétablir l’éclairage, réparer la commande de la porte et diagnostiquer l’affichage de l’ordinateur. |
| **2 — Salle réseau** | Rétablir une liaison RJ45, configurer l’adressage IPv4 et sécuriser le Wi-Fi. |
| **3 — L’atelier du code** | Afficher un message en Python, choisir une balise de titre HTML et écrire un titre Markdown. |
| **4 — Laboratoire réseau** | Configurer un pare-feu, résoudre un conflit IPv4 et choisir un masque de sous-réseau /26. |
| **5 — Défi mystère** | Une seule épreuve : explorer un labyrinthe, lire les inscriptions et découvrir son terminal central. |

L’ascenseur, situé en bas du bureau, devient accessible après les trois premières missions. Le chapitre 3 se débloque après les trois missions réseau ; le chapitre 4 se débloque après les défis Python, HTML et Markdown, puis le chapitre 5 après les trois défis du laboratoire réseau. L’ascenseur propose **Descendre d’étage, Monter d’étage et Retour au menu** ; Échap permet de rester dans la pièce. Le clavier à l’écran apparaît dans les trois exercices de code : saisissez le mot ou symbole manquant, ou l’exemple complet, puis validez.

Au **coin ressources du chapitre 3**, trois livres interactifs expliquent Python, HTML et Markdown en trois petites leçons chacun. La sélection et l’ouverture sont animées ; les exemples donnent aussi les réponses aux défis. Les livres restent consultables après les missions et respectent le réglage de réduction des animations.

Après les quatre premiers chapitres, le portable du **chapitre 5** propose **Y aller** pour entrer dans un labyrinthe. Les inscriptions sur les murs mêlent indices et commandes Linux / Windows. Le tableau garde le secret avec **???**. Le terminal affiche son clavier virtuel pour la connexion et les commandes ; Échap permet de reprendre l’exploration.

Après le chapitre 5, revenez au palier puis **descendez un étage à la fois jusqu’au premier niveau (rez-de-chaussée)**. Sortez par la porte en bas à gauche et traversez la cour jusqu’à **l’hôtel d’en face**. Son grand hall accueille une réception où réserver la **chambre 206**. Une panne du système de réservation vous conduit dans la salle informatique voisine ; réparez-la pour accéder aux escaliers. Le premier étage reste limité au palier. Au deuxième étage, un panneau vous guide vers la chambre 206 : déposez vos affaires, puis choisissez **Dormir** ou **Se poser sur le lit**. En restant assis, les choix **Dormir / Continuer à attendre** reviennent toutes les dix secondes, jusqu’au sommeil qui fait passer la nuit.

Au réveil, le panneau vous invite à **descendre au rez-de-chaussée** : cette première descente rapporte **50 points**. Entrez dans la salle du petit déjeuner et asseyez-vous à table. Le café oublié vous conduit à la machine en panne. Son panneau présente six fils : **A, B, C** en haut et **1, 2, 3** en bas. Reliez les couleurs identiques : **A–3 rouge, B–2 vert et C–1 marron**. Le fil sélectionné brille ; un nouvel appui le désélectionne. Une fois les trois paires reliées, prenez votre café, remontez dans la **chambre 206** et récupérez le sac à dos contenant l’ordinateur, pour **50 points supplémentaires**. Redescendez, sortez de l’hôtel et rejoignez l’arrêt de bus. Le trajet mène au bâtiment du CTF **sudo hack**, où cinq postes proposent des épreuves de phishing, journaux de connexion, Base64, permissions et flag final. Les réponses se saisissent au clavier physique ou virtuel. Chaque réussite débloque le poste suivant ; les indices restent consultables. Après les cinq épreuves, sortez et prenez le **bus de retour en ville**, près de l’hôtel. Vous pouvez ensuite revisiter les bâtiments et le CTF.

Entre les deux bâtiments, empruntez le **passage piéton** : attendez le **feu vert**, les voitures roulent lentement et s’arrêtent pour vous laisser passer. Une traversée commencée au rouge et terminée sans choc coûte **200 points**. En cas de collision, vous revenez au départ de cette traversée, avec votre progression conservée.

Les épreuves de l’hôtel bénéficient de décors plus détaillés, dans les mêmes tons doux : baies de serveurs, onduleur, chariot de maintenance, buffet et machine à café. Le diagnostic regroupe les quatre indices en cartes, et le câblage présente des connecteurs et des fils plus lisibles. Les nouveaux meubles possèdent leurs collisions ; les règles et les récompenses restent identiques.

Six **PNJ avec lesquels discuter** accompagnent l’enquête : première salle, dernier étage, buffet, entrée de l’hôtel, passage piéton et palier fermé de l’hôtel. Coiffures, tenues, accessoires et portraits les distinguent. Leurs bulles affichent leur nom à l’approche ; ils vous regardent et font un léger geste d’accueil. Approchez-vous par un côté libre et utilisez **Espace ou le bouton de face bas**. Le portrait et les boutons restent visibles pendant la lecture ; **↑↓** fait défiler les longs textes, **Espace** passe à la suite et **Échap / face droite** ferme la discussion. Les transitions respectent le réglage de réduction des animations.

La **carte en haut à gauche** affiche votre position et les PNJ dans l’hôtel. **→** l’affiche ou la masque ; **ZQSD ou le joystick** permettent de marcher. Les passages et la progression de l’hôtel sont sauvegardés.

Une **[fiche de solutions illustrée](solution/README.md)** regroupe les bonnes réponses de tous les chapitres, de l’hôtel et du CTF. Elle contient les solutions complètes.

Un **tableau de missions à droite de l’écran** affiche les objectifs du chapitre. Il se déplie ou se replie avec **T** ou le **bouton de face haut** de la manette. Les repères des missions disparaissent après leur réussite ; le bilan reste accessible depuis le menu Pause.

### Les points et la boutique

Les treize missions de l’enquête rapportent **50 points à leur première réussite**, soit **650 points**. La descente matinale au rez-de-chaussée et la récupération du sac ajoutent **50 points chacune**, puis les cinq épreuves Sudo Hack ajoutent **250 points**, puis les trois missions de City CIEL ajoutent **150 points**, pour **1 150 points au maximum par profil, avant achats, billets et pénalités**. Réparer la machine à café et prendre le bus ne donnent pas de points. Rejouer ou commencer une nouvelle partie ne réattribue pas les récompenses déjà obtenues.

Les pénalités retirent les points disponibles. Si le solde ne suffit pas, le reste devient une **dette**, visible en haut de l’écran et dans le profil. Les prochaines récompenses remboursent cette dette en priorité. Recommencer l’enquête conserve les pénalités et la dette.

La boutique propose des cadres, des thèmes et quatre emplacements de jeux, **Test 1, Test 2, Test 3 et Test 4**, à **200 points chacun**. Ces quatre jeux sont encore en préparation.

Les achats sont conservés dans le profil et apparaissent dans sa bibliothèque ou son inventaire. Un solde insuffisant empêche l’achat ; un article déjà possédé n’est pas facturé une seconde fois. Sans autre dépense ni pénalité, le parcours complet, hôtel et CTF compris, permet d’acheter les quatre jeux, avec 200 points restants.

### Les profils et Caramiel

Chaque joueur dispose de son pseudo, de sa progression, de ses points et de ses achats. Le profil actif et son avatar apparaissent en haut à gauche.

Le bouton **Dev · Super administrateur**, disponible dans **Profil** et lors de la première création, ouvre un profil séparé avec les **13 défis éducatifs, les épreuves de l’hôtel et les cinq postes du CTF déjà validés**, ainsi que **1 000 points au départ**. Les étages sont débloqués et le bus vers le CTF reste disponible. Réutiliser Dev conserve sa sauvegarde ; réinitialiser son parcours garde les défis validés, les achats et le solde.

Le **terminal Dev**, accessible depuis Profil ou le menu Pause, accepte `add coins 500` avec le montant de votre choix, `skip missions` pour passer l’objectif actuel et `reset missions` pour rejouer les défis. [Commandes triches](https://github.com/loghanmrsn/Console-logiciel/blob/main/solution/commandes%20triches.md).

Les déplacements et la caméra utilisent une interpolation commune ; le personnage accélère progressivement et s’arrête immédiatement au relâchement. Le filtrage des textures et le regard des PNJ sont affinés, dans la même direction artistique.

Dans **Profil → Personnaliser**, vous pouvez modifier votre pseudo. À la sélection d’un ancien profil, Caramiel remplace les anciennes apparences et les photos locales. Le logiciel retire les tenues de l’inventaire et conserve la progression, les points, les cadres, les thèmes et les jeux. Il garde une copie du profil précédent dans le fichier de sauvegarde `.bak` lors de la migration.

Le clavier virtuel propose les lettres minuscules, **⇧** pour les majuscules et **123** pour les chiffres et les caractères spéciaux. Le clavier physique reste utilisable.

### L’accueil et les paramètres

La barre inférieure donne accès à **Accueil, Boutique, Paramètres et Profil**. La bibliothèque propose deux présentations : l’enquête à gauche avec quatre jeux à droite, ou des couvertures de même taille avec défilement.

Les paramètres permettent de régler le son, le plein écran, la taille du texte, les animations, la transparence et les commandes. La rubrique **Apparence** propose six styles gratuits et des couleurs pour le fond et les boutons. **Crédits** se trouve à la fin des paramètres.

## Commandes principales

| Action | Clavier | Manette |
|---|---|---|
| Parcourir les menus | Flèches | Croix ou joystick gauche |
| Valider | Entrée | Bouton de face bas |
| Revenir en arrière | Échap | Bouton de face droit |
| Déplacer le personnage | Flèches ou ZQSD | Croix ou joystick gauche |
| Interagir | Espace | Bouton de face bas |
| Afficher ou masquer les missions | T | Bouton de face haut |
| Mettre en pause | P | Start / Menu |

Le bouton de face haut correspond généralement à **Triangle sur PlayStation, Y sur Xbox et X sur Nintendo**. Le test des commandes est disponible dans les paramètres.

## Sauvegardes

**Continuer** reprend l’enquête enregistrée, y compris l’étage atteint. La progression, les points, les achats et les réglages sont conservés localement.

- **Windows :** `%APPDATA%\console-ciel\`
- **Linux / Raspberry Pi :** `~/.local/share/console-ciel/` par défaut.

**Paramètres → À propos** affiche le dossier exact des données. Conserver une copie de ce dossier et de ses images personnelles avant une mise à jour.

## Sources et documentation

Les sources s’ouvrent avec **Godot 4.6.3 stable**, édition standard, à partir de `console-ciel/project.godot`.

- **Projet complet avec sources et logiciel :** [Windows](https://github.com/loghanmrsn/Console-logiciel/raw/refs/heads/main/console-ciel/builds/Console_CIEL_Projet_Complet_Windows_0.40.0.zip) · [Raspberry Pi](https://github.com/loghanmrsn/Console-logiciel/raw/refs/heads/main/console-ciel/builds/Console_CIEL_Projet_Complet_Raspberry_Pi_0.44.0.zip).
- **Installation détaillée :** [Windows](console-ciel/docs/WINDOWS.md) · [Raspberry Pi](console-ciel/docs/RASPBERRY_PI.md).
- **Fonctionnement :** [Enquête et missions](console-ciel/docs/ENQUETE.md) · [Profils et clavier](console-ciel/docs/PROFILS_ET_CLAVIER.md) · [Bibliothèque et thèmes](console-ciel/docs/BIBLIOTHEQUE_ET_THEMES.md).
- **Suivi du projet :** [Architecture](console-ciel/docs/ARCHITECTURE.md) · [Tests et livraisons](console-ciel/docs/DELIVERY.md) · [Problèmes connus](console-ciel/docs/KNOWN_ISSUES.md).
- **Crédits et licences :** [Consulter les licences](console-ciel/assets/LICENSES.md).

**Crédits :** Loghan pour le logiciel ; construction et assemblage par le binôme, nom à compléter.

L’hôtel possède une façade détaillée avec toiture, balcons et entrée vitrée. Après la réussite du labyrinthe, un panneau permet de revenir à son entrée en conservant la mission validée et les points.

Après une réussite, **Rejouer cette mission** permet de refaire uniquement le défi concerné. Toutes les validations, les étages débloqués et les points sont conservés ; aucune récompense supplémentaire n’est attribuée. La remise à zéro complète reste une action distincte depuis **Nouvelle partie**.

Le bus devant Sudo Hack permet de **revenir en ville à tout moment**, même avant la fin du CTF. Les épreuves réussies et les points restent conservés ; reprenez le bus en ville pour continuer.

Les paramètres permettent de choisir quatre ambiances musicales et de personnaliser les touches du clavier et les boutons de manette. Maintenez **Maj** ou **le joystick gauche enfoncé** pour sprinter (+10 %). L’ascenseur du premier bâtiment propose aussi le choix direct d’un étage déjà débloqué. Les livres du chapitre 3 expliquent les exercices. Rejouer une mission conserve la progression du reste de l’enquête.

Le bus de la ville propose deux destinations : **1 · CTF Sudo Hack** et **2 · Lycée Louise Michel de Ruffec**. Découvrez son parvis inspiré de la photo fournie, le logo conservé près du nom sur la façade et son accueil : six postes, baies réseau, tableau et mobilier. Les prochains défis de cette salle seront ajoutés ensuite. Le retour en ville conserve votre progression.

Les drapeaux de la mairie, l’enveloppe de La Poste et les fleurs du fleuriste aident à se repérer. Les jets de la fontaine s’animent quand le bassin entre dans le champ de la caméra.

L’entrée du lycée conduit à l’accueil. Le PNJ **Surveillant**, une surveillante blonde avec un pull ample modélisée dans Blender, propose de vous accompagner au couloir des ateliers ou de rester ici. Le trajet animé montre les escaliers puis le couloir en 2,6 secondes, avec possibilité de le passer. Ce trajet ne résout aucun exercice et ne modifie pas les points. La salle cyber reste accessible depuis le couloir ; son ancien exercice de câblage est conservé.

L’atelier du lycée s’appelle **City CIEL**. Une porte à gauche mène au laboratoire réseau, avec murs en relief, postes, routeur et switch. Trois missions guidées (50 points chacune) apprennent le masque **IPv4 /24**, le préfixe **IPv6 /64** et le routage entre deux réseaux. IPv4 contient **32 bits**, IPv6 **128 bits**. Un cours et un clavier virtuel restent disponibles.

La place des Tilleuls réunit **14 bâtiments et un internat en travaux** autour de la fontaine. Caramiel se déplace en pixel art dans quatre directions. **Bus : 1 € = 10 points par trajet**, aller et retour ; montée, paiement, attente assise et descente sont animés. Un accès à pied reste gratuit. La carte se masque avec son raccourci (→ par défaut) ; utilisez D ou le joystick pour marcher à droite.

Les commerces disposent d’enseignes encadrées ; la Poste porte une grande enveloppe. Cafés, bar et restaurants ont des tables avec tasses, chaises et ardoises de menu. L’intérieur du bus est dessiné en perspective, avec allée, sièges, poste de conduite, portes et valideur de billet.

La rue du centre rejoint maintenant l’avenue par une intersection en T. Les chaussées restent continues aux croisements et aux ronds-points ; les trottoirs et les marquages ne coupent plus les raccords. La carte inclut cette liaison.

Six passants suivent les allées du parc et des commerces. Deux boucles routières desservent la place et le quartier ouest.

Les quatre entrées jouables sont indiquées sur la carte. Depuis la fontaine, le lycée Louise Michel se trouve au nord, Sudo Hack à l’est, le Ritz et le bâtiment A au nord-ouest.

La version **0.33.0** ajoute l’accueil du lycée et l’accompagnement par la surveillante. La grande pancarte du parvis est supprimée. Les deux escaliers de l’hôtel et ceux des paliers sont droits, avec marches en pierre et rampes. Les décors de ville, la fontaine animée, les ateliers et les sauvegardes sont conservés. [Détails du rendu](console-ciel/docs/REALISME.md).

Les postes informatiques disposent d’écrans sur pieds agrandis. Le couloir des ateliers conserve une seule porte vers City CIEL ; les autres portes et les inscriptions murales et au sol sont retirées. Le retour à l’accueil reste accessible.

Les animations de repos et de marche de Caramiel partagent une planche transparente. Pour la régénérer depuis `console-ciel/` avec Godot 4.6.3, utilisez `godot --headless --script tools/bake_walk.gd`. Ajoutez `-- /tmp/variantes.png` pour produire la grille des 40 combinaisons à partir de `assets/art/character/caramiel.json`. Le jeu charge uniquement la planche caramel au chapeau violet à chevrons.

<details>
<summary>Anciens essais 3D et dressing, actuellement désactivés</summary>

La version **0.33.0** améliore les matières du personnage : peau au relief discret, mèches, coton, maille, denim, cuir, feutre et paille. La boutique propose une section **Dressing 3D** avec vignettes des articles, recherche, filtres, choix de couleur et essayage. Le prix, la disponibilité et l’équipement sont distingués. Acheter et porter restent deux actions séparées ; les achats utilisent uniquement les points de mission. La section **Jeux et thèmes** reste disponible. Le gabarit et les collisions sont conservés.

La version **0.34.0** corrige les rotations qui finissaient par coucher le personnage. La marche et les retours à l’arrêt repartent d’une pose propre, y compris après une animation assise.

Depuis l’accueil, **Balade au parc des Cimes** ouvre le jardin, la serre, le refuge et le sentier du belvédère. Les sweats à capuche et cardigans ont des poches de toile avec rabats, coutures et boutons.

</details>

Sur la place, le panneau près de la fontaine propose deux missions par jour. Une bonne réponse rapporte 15 points, une fois par mission et par profil. L’internat en chantier est visible à côté du lycée. Les trois avatars ont des épaules, des avant-bras et des mollets remodelés. Dans les ateliers, chaque poste pédagogique porte un repère au sol. À pied, la porte du lycée mène à l’accueil. En bus, on descend devant cette même façade, sur le trottoir.

La version **0.38.1** retire la présélection et la tenue Madison du dressing et de la boutique. Les anciens profils restent lisibles : le haut retiré apparaît comme un T-shirt blanc, sans supprimer l’historique des achats ni modifier le solde.

## Version Rust (prototype)

Le [guide du prototype Rust](rust-ciel/README.md) détaille les commandes et les tests. Cette version fonctionne hors ligne, indépendamment de Godot. Elle ne lit ni ne modifie les sauvegardes Godot.

Dans le menu en français, choisissez **Commencer** avec Entrée. Sur la place des Tilleuls, déplacez Caramiel avec les flèches ou ZQSD, maintenez Maj pour sprinter et utilisez Échap pour mettre le jeu en pause ou reprendre. Ce premier parcours en 800 × 480 reprend les sprites de Caramiel, la fontaine animée et les collisions de la place.

### Lancer sur Linux PC ou Raspberry Pi ARM64

Sur un PC Linux x86-64 ou un Raspberry Pi 4 sous Raspberry Pi OS **64 bits** avec bureau (Bookworm ou plus récent), utilisez Rust et Cargo (testés en 1.85.1), un éditeur de liens C tel que GCC, SDL2 ≥ 2.0.12, libpng 1.6, libgcc et la glibc. Sous Bookworm, les paquets de rendu sont `libsdl2-2.0-0` et `libpng16-16`.

Depuis la racine du dépôt, exécutez ces commandes sur la machine qui fera tourner le jeu. Cargo compile pour son architecture sans télécharger de dépendances.

```bash
cd rust-ciel
cargo test --locked --offline
cargo run --release --locked --offline
```

Si vous disposez du ZIP de test précompilé, ouvrez un terminal dans le dossier contenant les exécutables et lancez `./console-ciel-x86_64` sur PC Linux ou `./console-ciel-arm64` sur Raspberry Pi. Ces exécutables utilisent les mêmes bibliothèques système et fonctionnent sans Rust ni Cargo.

### Vérifications

Les cinq tests Rust passent. Le parcours a été rejoué à froid sous Linux x86-64 dans une fenêtre SDL sur écran X11 virtuel, avec des entrées clavier simulées. Les vérifications couvrent le menu, les déplacements, les collisions, la pause, la reprise et la sortie. L’exécutable Linux ARM64 a été compilé et son format vérifié. **L’essai sur un Raspberry Pi physique reste à faire.**
