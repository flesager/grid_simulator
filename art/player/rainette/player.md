# La Rainette

![La Rainette](concept.png)

Le dessin, à droite, de gauche à droite et de haut en bas : avance, recharge, vu dans l'autre sens ; tire à gauche, à droite, des deux ; blessé, presque mort, meurt. En bas à gauche : à la taille du jeu.

## Idée

Une petite grenouille blanche avec un sac à voix sur chaque joue : le petit, bleu, chante aigu ; le gros, rouge, chante grave.

## Inspiration

La nature : chez les grenouilles vertes, le mâle a vraiment deux sacs vocaux, un à chaque coin de la bouche, qu'il gonfle pour chanter. Un animal qui vit de ses ondes, et que l'on voit de dessus.

De moi : les deux sacs inégaux et colorés, le blanc, les cinq taches du dos qui comptent la coque.

À savoir : un très vieux jeu connu fait traverser une route à une grenouille vue de dessus, verte. Seuls l'animal et la vue sont communs. Pas de mythe ici, mais elle va bien avec des monstres venus des eaux.

## Comment il se montre

- **Avance** : les pattes arrière s'allongent, elle nage plus qu'elle ne saute.
- **Tire** : le sac du côté qui tire se vide d'un coup, avec l'onde ; des deux côtés pour le vert.
- **Recharge** : le sac se regonfle et reprend sa couleur. C'est le canon le plus lisible des trois propositions : plein, il est prêt.
- **Blessée** : cinq taches grises sur le dos, une par point de coque. À chaque coup, une tache noircit. À un point, elle ferme les yeux et tremble.
- **Meurt** : les deux sacs éclatent, elle coule ; trois bulles et un rond dans l'eau. Au point de passage, elle remonte à la surface.

## Contour

En cases, nez vers le haut, centre en (0, 0), `y` vers le bas, contour sombre de 0,3 :

- pattes arrière, traits de 1,15 : (1,6, 2,6) (4,7, 1,7) (2,9, 4,1) (4,7, 6,1), et le miroir ; pattes avant, traits de 0,95 : (2,2, -0,7) (4,1, 0,1) (4,9, -1)
- sac gauche, bleu : rond en (-4, -2,6), rayon 1,75 ; sac droit, rouge : rond en (4,4, -2,6), rayon 2,35 (rayon à 42 % quand il est vide)
- corps : (0, -5,7) (1,9, -5,2) (3,3, -3,2) (3, -1) (2,5, 1) (2,3, 3) (1,1, 4,2) (0, 4,4), et son miroir
- yeux : ronds blancs en (±1,75, -3,9), rayon 1,2 ; pupilles, rayon 0,7
- taches, rayon 0,4 : (0, -1,5) (±1,15, -0,1) (±0,75, 1,7)

## Pour l'intégrer

- **Taille** : 12 x 13 cases avec les pattes, 7 x 10 sans elles. Lisible à 80 %.
- **Existe déjà** : `loaded` donne directement la taille du sac ; tout est en ronds, polygones et traits.
- **Manque** : l'allongement des pattes selon la vitesse ; l'animation de mort.
- L'onde part ici des joues : faire naître le tir à l'avant du sac, ou laisser les canons où ils sont, l'écart se verra peu.
