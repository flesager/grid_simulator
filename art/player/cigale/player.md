# La Cigale

![La Cigale](concept.png)

Le dessin, à droite, de gauche à droite et de haut en bas : avance, recharge, vu dans l'autre sens ; tire à gauche, à droite, des deux ; blessé, presque mort, meurt. En bas à gauche : à la taille du jeu.

## Idée

Une cigale blanche qui chante par ses flancs : une membrane bleue à gauche, une rouge à droite, sous les ailes. En mourant, elle laisse sa mue.

## Inspiration

Mythe grec : Platon raconte (*Phèdre*, 259) que les cigales étaient des humains si charmés par le chant des Muses qu'ils oublièrent de manger, et moururent en chantant. La nature fait le reste : la cigale chante avec deux membranes, une de chaque côté du corps, et sort de son ancienne peau pour grandir.

De moi : les couleurs, les ailes en flèche, les bandes du ventre qui comptent la coque, et la mue comme mort. Je ne connais pas de personnage qui lui ressemble ; les insectes vus de dessus sont courants dans les jeux de tir, d'où l'allure ronde et les gros yeux.

## Comment il se montre

- **Avance** : les ailes vibrent.
- **Tire** : l'aile du côté qui tire s'écarte d'un coup et découvre sa membrane ; les deux pour le vert.
- **Recharge** : la couleur se retire de l'aile et la remplit à nouveau, de l'épaule vers la pointe.
- **Blessée** : cinq bandes sur le ventre, une par point de coque ; elles noircissent une à une. À un point, elle tremble.
- **Meurt** : le dos se fend, une lumière s'échappe, et il ne reste que la mue, vide et grise. Au point de passage, une cigale neuve en sort. C'est la mort la plus naturelle pour un jeu où l'on recommence.

## Contour

En cases, nez vers le haut, centre en (0, 0), `y` vers le bas, contour sombre de 0,3 :

- aile droite : (1,2, -3) (3,9, -1,8) (5,5, 1,8) (6,1, 5,9) (4, 5,2) (2, 2) ; la gauche en miroir
- membrane droite, rouge : (1,9, -1,8) (3,5, -1) (4,7, 2) (5,1, 4,5) (3,8, 4) (2,5, 1,6) ; la gauche, bleue, en miroir
- corps : (0, -3) (2, -2,6) (2,1, 1) (1,5, 4,4) (0, 6,6), et son miroir
- tête : (0, -6,1) (1,9, -5,8) (3,6, -4,5) (3,1, -2,7) (1,5, -1,9) (0, -1,7), et son miroir
- yeux : ronds sombres en (±2,55, -4,15), rayon 1
- bandes : cinq traits de 0,5, de y = 0,7 à 4,9

## Pour l'intégrer

- **Taille** : 12 x 13 cases. Lisible à 80 %. C'est elle qui indique le mieux la direction : sa forme est une flèche, comme le vaisseau actuel.
- **Existe déjà** : `loaded` pour les membranes, les points de coque, la visée.
- **Manque** : savoir si un canon tire en ce moment, pour l'aile ; la mue laissée sur place ; l'animation de sortie.
- Elle n'a pas de bouche visible : c'est la proposition la plus éloignée de l'idée de départ.
