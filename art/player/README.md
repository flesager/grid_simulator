# Ce qui incarne le joueur

Trois propositions, une à choisir. Rien n'est encore dans le jeu.

![Les trois propositions](sheet.png)

| Proposition | Ce que c'est | Les deux canons | La coque (5 points) | En une ligne |
|---|---|---|---|---|
| [Écho](echo/player.md) ([en](echo/player.en.md)) | Une voix à deux têtes (mythe grec) | Deux bouches : une petite bleue, une grande rouge | Cinq perles de la queue | **La préférée** : les deux bouches, et le plus de caractère |
| [La Rainette](rainette/player.md) ([en](rainette/player.en.md)) | Une petite grenouille blanche | Deux sacs à voix, un petit et un gros, qui se gonflent | Cinq taches du dos | La plus lisible : un sac plein est un canon prêt |
| [La Cigale](cigale/player.md) ([en](cigale/player.en.md)) | Un insecte qui chante par ses flancs (mythe grec) | Deux membranes sous les ailes | Cinq bandes du ventre | La meilleure direction, et une belle mort : elle laisse sa mue |

## Dans le jeu

Par-dessus de vraies ondes du jeu, à sa taille réelle (3 points par case),
dans huit directions. De haut en bas : le vaisseau actuel, Écho, la
Rainette, la Cigale ; puis les mêmes à 80 %.

![Les propositions sur les ondes du jeu](en-jeu.png)

## Les règles communes

- Presque blanc, avec un contour sombre : lisible sur toutes les ondes. Bleu
  à gauche, rouge à droite.
- Le côté rouge est toujours plus grand que le bleu, chez Écho et la
  Rainette : ondes longues et larges d'un côté, courtes et précises de
  l'autre.
- La couleur se vide au tir et revient avec la recharge.
- La coque se lit sur le corps : cinq signes, un de moins par coup.

## Dans chaque dossier

- `concept.svg` et `concept.png` : le dessin et ses états ;
- `shape.txt` et `shape.png` : une réduction en 13 x 13 cases, pour
  comparer ; le jeu le dessinera avec les contours donnés dans la fiche ;
- `player.md` (français) et `player.en.md` (anglais) : la fiche.

`python3 art/monsters/render.py` refait les images, sauf `en-jeu.png`.
