# Écho

![Écho](concept.png)

Le dessin, à droite, de gauche à droite et de haut en bas : avance, recharge, vu dans l'autre sens ; tire à gauche, à droite, des deux ; blessé, presque mort, meurt. En bas à gauche : à la taille du jeu.

## Idée

Une petite créature à deux têtes sur une seule queue : une voix et son écho. La petite bouche siffle, la grande gronde ; ensemble, elles chantent juste.

## Inspiration

Mythe grec : Écho, la nymphe qui n'eut plus de corps, seulement une voix, et qui répétait la fin des phrases (Ovide, *Métamorphoses*, livre III). Ici, la voix s'est refait un corps, assez grand pour elle et son écho.

De moi : tout le dessin. Un corps de têtard blanc, deux têtes inégales, une queue en perles.

À savoir : il existe un jeu de réflexion récent où l'on joue un chien à deux têtes, l'une rouge et l'autre bleue, une à chaque bout d'un long corps. Les couleurs viennent ici de nos canons, et le reste est différent (têtes côte à côte, vues de dessus, corps blanc, queue, pas un chien), mais l'idée « deux têtes, rouge et bleue » est commune.

## Comment il se montre

- **Avance** : la queue ondule derrière, avec un peu de retard.
- **Tire à gauche** : la petite tête ouvre la bouche et ferme les yeux ; l'autre regarde.
- **Tire à droite** : la grande tête fait de même.
- **Tire des deux** : les deux têtes chantent, yeux fermés.
- **Recharge** : la couleur quitte le museau et y remonte, comme le souffle qui revient.
- **Blessé** : la queue a cinq perles, une par point de coque. À chaque coup, la dernière se détache. À un point, il tremble.
- **Meurt** : le corps s'efface ; il ne reste que les deux bouches et leurs ronds dans le noir, puis le silence. Au point de passage, la voix revient et le corps se redessine autour d'elle.

## Contour

En cases, nez vers le haut, centre en (0, 0), `y` vers le bas. À dessiner dans cet ordre, contour sombre de 0,3 :

- queue, cinq ronds (x, y, rayon) : (0, 3,7, 1,6) (0, 4,9, 1,3) (0, 5,9, 1,05) (0, 6,6, 0,8) (0, 7,2, 0,6)
- nageoire droite : (1,6, 0,6) (4,2, 1,5) (5, 3) (3,2, 2,9) (1,5, 2,8) ; la gauche en miroir
- corps : (0, -0,5) (1,6, -1,6) (3, -0,6) (2,5, 1,2) (1,7, 3,2) (0, 3,9), et son miroir
- tête gauche : (-4,1, -4,1) (-2,9, -4,5) (-1,9, -3,7) (-1, -2,5) (-0,9, -0,9) (-2,1, 0,3) (-3,8, 0,4) (-4,9, -0,7) (-5,2, -2,2) (-5,1, -3,5)
- tête droite : (4,1, -5,3) (5,4, -4,6) (5,7, -2,9) (5,4, -1,1) (4,1, 0,4) (2, 0,4) (0,4, -1) (0,4, -2,9) (1,4, -4,5) (2,6, -5,6)
- museaux : le tiers avant de chaque tête, bleu et rouge ; bouches : ovales sombres au bout

## Pour l'intégrer

- **Taille** : 11 x 13 cases. Lisible aussi à 80 % (9 x 10,5). Le corps qui touche les murs reste celui d'aujourd'hui (rayon 3) ; dans les passages de 12 cases, 80 % est plus sûr.
- **Existe déjà** : le remplissage de chaque canon (`loaded`), la visée, les points de coque.
- **Manque** : savoir si un canon tire en ce moment ; la queue qui suit avec retard ; l'animation de mort.
- Les bouches sont à 3,5 cases de l'axe, les canons à 2,25 : rapprocher les têtes ou écarter un peu les canons.
