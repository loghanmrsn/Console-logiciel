Console CIEL · tiloloti · Édition Enquêtes
Windows 10 et 11 x64

1. Clic droit sur le ZIP puis « Extraire tout » dans un nouveau dossier.
2. Ouvre le dossier Tiloloti et double-clique sur Tiloloti.exe.
   Laisse SDL2.dll et commandes.ini à côté de l’exécutable.
3. Choisis Jouer puis crée un profil ou reprends ta partie.
   Les graphismes et le son de confirmation sont intégrés dans l’EXE.
   Aucun accès Internet ni outil de développement requis.

Mode tactile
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

Commandes
• Flèches ou ZQSD pour marcher, Maj pour sprinter, Espace pour interagir.
• Échap ou P pour la pause. Accueil enregistre la partie et ouvre le lanceur.
• F11 pour le plein écran sans bordure. En fenêtre, tire sur un bord
  pour redimensionner. Des bandes peuvent apparaître pour garder le format.
• F3 ou clic sur le compteur pour le masquer ou le réafficher.
• F1 pour le guide. Enquêtes ouvre les quatre dossiers. Choisis le niveau,
  utilise Examiner au poste, relève les indices puis valide la réparation.
• Manette reconnue par SDL2, croix ou stick gauche, A pour valider,
  B pour revenir, Start pour la pause. Stick droit et A pour pointer.
• Souris ou écran tactile. Pour marcher au tactile, glisse sous les boutons.
• Paramètres permet de tester les commandes, de régler l’affichage,
  les animations, le son de confirmation et de créer une copie locale.
  Les fonctions GPIO et SPI du Pi sont désactivées sous Windows.

Sauvegardes
Avant d’essayer cette édition, ferme le jeu et copie ton dossier existant.
Ouvre l’Explorateur et colle dans sa barre d’adresse
%LOCALAPPDATA%\console-ciel-rust

Ce dossier appartient à la version Rust. Les anciennes parties Windows
dans la ville et les quatre intérieurs d’origine restent lisibles. Après
une nouvelle sauvegarde, l’ancien EXE peut ne plus lire le nouveau format.
Pour transférer un profil depuis le Pi, ferme le jeu des deux côtés et
copie ensemble profil-<id>.ciel et journal-<id>.ciel s’il existe depuis
~/.local/share/console-ciel-rust/. Garde les mêmes noms. Ne remplace
aucun fichier existant sans copie de sécurité. Choisis ensuite Profil.
Le script d’essai tactile du Pi utilise le dossier suivant
~/ciel-essai-tactile/console-ciel-rust/ sur le Pi.
