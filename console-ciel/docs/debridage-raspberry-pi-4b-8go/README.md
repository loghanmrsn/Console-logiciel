# Performances de Console CIEL sur Raspberry Pi 4B 8 Go

Le réglage qui peut le plus aider en ville est l’accélération vidéo du Pi. Avec le lanceur compatible sous X11, le processeur dessine les images via Mesa llvmpipe. Les 8 Go de RAM permettent de stocker les données, mais la cadence dépend aussi du temps nécessaire pour dessiner chaque image.

## Essayer le GPU intégré

Depuis le bureau de Raspberry Pi OS 64 bits, ouvre un terminal dans le dossier extrait de la version 0.42.0 et lance le jeu.

```bash
CIEL_GPU=systeme bash ./Lancer_Console_CIEL.sh
```

Lis la ligne OpenGL affichée au démarrage. **V3D** indique que Mesa utilise le GPU VideoCore du Pi 4. **llvmpipe** indique un rendu par le processeur. Le résultat dépend du pilote et de la session de bureau. Parcours le même trajet depuis la fontaine avec la même taille de fenêtre pour juger la fluidité. En cas d’erreur EGL ou pour retrouver ton lancement habituel, ferme le jeu puis exécute simplement la commande suivante.

```bash
bash ./Lancer_Console_CIEL.sh
```

## Vérifier si le Pi réduit sa fréquence

Pendant le jeu, ouvre un second terminal. La commande suivante lit la température du processeur, sa fréquence instantanée et les indicateurs du firmware toutes les deux secondes. Appuie sur Ctrl+C pour quitter.

```bash
watch -n 2 'vcgencmd measure_temp && vcgencmd measure_clock arm && vcgencmd get_throttled'
```

La valeur `0x0` indique que le firmware ne signale aucun bridage depuis le démarrage. Le bit 0 signale une sous-tension en cours, le bit 2 un bridage en cours. Les bits 16 et 18 mémorisent ces événements depuis le démarrage. Utilise une alimentation USB-C adaptée au Pi 4 (5,1 V / 3 A) et un boîtier ventilé si les ralentissements apparaissent après plusieurs minutes de jeu. [Documentation officielle des commandes de diagnostic](https://www.raspberrypi.com/documentation/computers/os.html#vcgencmd)

## Réduire la charge du bureau

Ferme les onglets vidéo et essaie une résolution de bureau de **1280 × 720** dans les préférences d’affichage de Raspberry Pi OS. Le profil de jeu vise **30 images/s**, soit environ **33 ms par image**. Le jeu adapte la résolution du monde à la taille de sa fenêtre et dessine les menus et le texte de l’interface à la résolution de l’écran.

Ces essais se font aux fréquences prévues par le firmware. La cadence soutenue sur ton Pi se vérifie après plusieurs minutes de marche, avec ta propre alimentation et ton refroidissement.
