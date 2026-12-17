# Ville CIEL et bus

La ville regroupe 14 bâtiments et un internat en travaux sur une carte de 4 520 × 3 060 unités. Six passants circulent près des commerces et de la place des Tilleuls. Les quatre allées autour de la fontaine permettent de rejoindre les passages piétons.

[Vue d’ensemble](screenshots/place_0.44.0/ville.png) · [Fontaine et personnage 2D](screenshots/place_0.44.0/fontaine.png)

Le Ritz et le bâtiment A restent à leurs anciennes positions, proches l’un de l’autre, au nord-ouest de la carte. Le parc est au centre. Les façades Sudo Hack et Louise Michel permettent de rejoindre à pied les entrées de ces bâtiments. Les arrêts existants disposent d’une signalétique de ligne et de tarif.

**Carte :** → affiche ou masque la carte par défaut ; **D** ou le joystick permet de marcher à droite. Les touches restent personnalisables. Le panneau de circulation du passage central apparaît près de celui-ci ; les autres feux sont visibles dans le décor. Le passage central conserve sa pénalité de 200 points au rouge et son retour au trottoir en cas de choc. Les voitures sont lentes et celles des nouveaux axes cèdent à proximité du joueur. La pause arrête les passants et les véhicules.

**Billet virtuel : 1 € = 10 points par trajet**, y compris le retour en ville. Aucun argent réel ni portefeuille en euros séparé. Choisissez une destination à l’arrêt du centre :

- **1 · Sudo Hack** ;
- **2 · Lycée Louise Michel**.

Le sac et l’ordinateur de l’histoire sont nécessaires avant le départ. Après validation, une courte séquence montre la montée, le paiement, l’attente assise (« En attente de destination… ») et la descente. « Passer l’animation » ou Échap termine la séquence ; le billet est déjà payé. L’option de réduction des animations permet une arrivée directe.

Le solde et l’arrivée sont sauvegardés ensemble avant l’animation. Une erreur d’écriture laisse le joueur sur place et ne débite rien. Fermer le jeu pendant la séquence reprend au point d’arrivée sans payer une deuxième fois.

Si le solde est inférieur à 10 points, le bus refuse le billet sans créer de dette. Vous pouvez rejoindre les façades des destinations à pied ; aux arrêts Sudo Hack et du lycée, « Retour à pied · gratuit » permet aussi de revenir en ville. Les missions, les récompenses déjà acquises et la dette éventuelle sont conservées.

La Poste se reconnaît à son enveloppe et la mairie à ses drapeaux. Le café et le restaurant disposent de terrasses de part et d’autre de leur porte.

L’animation de bus présente une cabine en perspective : allée centrale, six sièges visibles, passagers, vitres et paysage défilant, éclairage, mains courantes, boutons d’arrêt, conducteur et tableau de bord, portes vitrées et marches. La carte de paiement rejoint le valideur, puis le joueur s’assoit avant de descendre. Le tarif, la sauvegarde et les commandes de passage de l’animation restent identiques. La cabine s’adapte également aux fenêtres de 800 × 480.

Deux boucles routières relient la place au quartier du Ritz. Le panneau des missions quotidiennes se trouve juste au nord-est du bassin.

Depuis la fontaine, prends l’allée nord pour rejoindre le lycée et l’allée est pour rejoindre Sudo Hack.

La sortie du lycée et l’arrêt de bus donnent directement sur le parvis. L’internat en travaux se trouve à droite du lycée.

Quatre petits repères permanents indiquent les portes accessibles : bâtiment A, Ritz, Sudo Hack et lycée. Leur diamètre à l’écran reste constant lorsque la caméra change de zoom ; ils ne dépendent pas de la portée d’interaction. La carte distingue ces entrées du bus. Les façades décoratives ne reçoivent pas de faux repère d’entrée. Les portes du lycée et du CTF dans leurs zones d’arrivée sont également repérées.
