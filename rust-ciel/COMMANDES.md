# tiloloti · Commandes et diagnostic

Le jeu fonctionne au clavier, à la souris, au tactile et avec une manette
reconnue par SDL2. Aucun périphérique physique supplémentaire n’est requis.
Le lanceur lit le fichier `commandes.ini` situé à côté du programme.
Le binaire seul utilise les réglages standards si `CIEL_CONTROLS` est absent.
Pour tester une autre configuration, indiquer son chemin dans cette variable.

## Utilisation

- **Accueil** — Flèches ou croix pour naviguer, A pour choisir, Y pour l’aide.
- **Partie** — Stick gauche analogique, croix, flèches, ZQSD ou glissement.
  Une gâchette ou Maj permet le sprint. A ou Espace interagit, Start ouvre
  la pause, Select affiche le plan en ville.
- **Pointeur** — Déplacer le stick droit et appuyer sur A pour cliquer.
  Une direction à la croix masque le pointeur. Utile notamment dans le studio.
- **Pseudo** — Croix et A pour écrire, X pour effacer, Y pour Maj, Select
  pour valider. Les touches tactiles et le clavier physique restent actifs.
- **Paramètres → Tester les commandes** — Entrer avec Select ou le bouton.
  Appuyer un par un sur les boutons, bouger les deux sticks, puis relâcher.
  Les valeurs X/Y sont normalisées, ADC affiche les mesures MCP3008 brutes.
  Un tiret indique un canal non lu. Quitter avec Retour, Échap ou Start et
  Select ensemble. Les tests de boutons n’exécutent pas les actions du jeu.
- **Affichage** — F11 change de mode. F3 ou un appui sur le bandeau masque
  le compteur. Toucher la même zone pour le retrouver. À l’arrêt, « Repos »
  est normal. Moy. et P95 portent sur les intervalles en rendu continu.
  Coût donne le travail maximal d’une image hors sommeil du limiteur.
  RAM indique la mémoire résidente du processus, en Mio. En atelier, masquer
  le bandeau pour relire le sous-titre.

## Manette USB

Une seule manette SDL2 à la fois. La ligne usb donne les sources des
16 commandes dans l'ordre suivant. La même table donne le numéro par
défaut de chaque source. Pour intervertir A et B, remplacer les deux
premiers nombres par 1 0. Conserver chaque nombre de 0 à 15 une fois.

| 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
|---|---|---|---|---|---|---|---|
| A | B | X | Y | Select | L2 | Start | L3 |

| 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 |
|---|---|---|---|---|---|---|---|
| R3 | L1 | R1 | Haut | Bas | Gauche | Droite | R2 |

L2 et R2 utilisent le seuil SDL de 12 000 sur 32 767. L3 et R3 sont les
clics des sticks visibles dans le test. usb_dead règle la zone morte des
quatre axes USB, de 0 à 24 000. Relancer après modification.

## GPIO et MCP3008 · Validation physique obligatoire avant activation

Le fichier livré indique `gpio=false`. Laisser ce réglage tant que le schéma
n’est pas confirmé. Le logiciel n’ouvre alors ni GPIO ni SPI. Les nombres
commentés sont des exemples de syntaxe, aucun brochage de la console
n’a été supposé. Ne jamais câbler sous tension. Vérifier le 3,3 V, la masse
commune et la compatibilité des tensions avec la carte. Ne jamais appliquer
5 V aux entrées du Pi.

1. Vérifier que le contrôleur du Pi 4 correspond à /dev/gpiochip0 et que
   les lignes prévues ne sont utilisées ni par l’écran ni par un autre
   périphérique. Les numéros sont des offsets BCM, pas des numéros physiques.
   Les boutons sont des entrées actives à l’état bas, avec résistance de
   rappel externe au 3,3 V et contact à la masse. Le code ne pilote aucune
   sortie GPIO. Les lignes 0, 1 et 7 à 11 sont réservées.
2. Inscrire uniquement les boutons câblés, un par ligne. Reprendre exactement
   les noms du tableau. Régler debounce_ms entre 1 et 100. À 30 lectures/s,
   un changement doit être stable sur plusieurs lectures. Un appui très bref
   peut être manqué.
3. Pour les sticks analogiques, vérifier SPI0 CE0, /dev/spidev0.0, mode 0,
   dédié au MCP3008. Les lectures utilisent 500 kHz et 8 bits par transfert.
   Ne pas partager CE0 avec l’écran. Sans axe défini, aucun accès SPI.
4. Chaque ligne LX, LY, RX ou RY indique dans cet ordre le canal (0 à 7),
   le minimum, le centre, le maximum, la demi-largeur de zone morte et le
   signe (1 ou -1). Ne pas déclarer de canal flottant. Une fois le câblage
   validé, activer explicitement gpio=true et relancer. Lire au repos puis
   aux butées les valeurs ADC dans le test, adapter les quatre lignes et
   relancer. La zone morte doit couvrir le bruit de repos et rester plus
   petite que la course de chaque côté. Le signe inverse le sens de l’axe.
5. Les lectures utilisent les droits ordinaires de la session. Si la
   configuration est invalide, si le périphérique manque ou si une lecture
   échoue, l’interface reste utilisable au clavier et au tactile. Un bus
   SPI ouvert ne prouve pas qu’un MCP3008 est présent. Désactiver le mode
   si les valeurs sont incohérentes et vérifier le montage hors tension.

Le prototype ne détecte pas automatiquement le câblage et n’écrit pas de
calibration dans les sauvegardes. Contrôleur USB, GPIO, SPI, dalle tactile
et performances sur Raspberry Pi restent à valider physiquement.

## Enquêtes

À l’accueil, ouvrir Enquêtes après avoir choisi un profil. Au poste, A ou
Espace ouvre le dossier. Sélectionner un élément avec les flèches ou la
croix puis A pour le mesurer. Un contact tactile effectue ces deux actions.
Une deuxième sélection relit le relevé. Y ou F1 bascule l’indice.
Valider le diagnostic, lancer la réparation et tester. Utiliser le stick
droit et A dans l’éditeur web pour les touches virtuelles. Au rapport,
parcourir les commandes avec la croix, puis A pour tester et signer.
B revient au poste. En cas d’interruption, rouvrir le dossier via Enquêtes.

Dans Paramètres, Y ou F1 affiche les gestes. Select ouvre le test de la
manette. Le bouton Audio active le son de confirmation des menus.
