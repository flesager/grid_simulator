# La Grande Oreille

![La Grande Oreille](concept.png)

## Idée

Une station d'écoute abandonnée qui continue d'espionner. Elle ne voit rien : elle entend d'où vient chaque tir, et répond à cet endroit.

## Inspiration

Thème contemporain : la surveillance, l'écoute de masse, la machine que personne n'a éteinte. Aucune œuvre précise : les formes viennent d'objets réels, les paraboles des radiotélescopes et les treillis des antennes. Son cœur a la forme de la cochlée, le limaçon de l'oreille interne.

De moi : une machine qui entend au lieu de voir, les trois capteurs chacun au foyer d'une parabole.

Ce qui a été évité exprès : l'œil rouge unique et la voix de l'ordinateur froid, déjà pris par des films et des jeux célèbres. Elle n'a ni œil, ni visage, ni voix.

## Combat

- **Déplacement** : au centre de la salle, elle tourne par quarts de tour vers le dernier bruit.
- **Attaque** : une seconde après un tir du joueur, elle envoie une onde à l'endroit d'où il est parti. Tirer puis bouger. Un tir qui rebondit la trompe : elle vise le miroir.
- **Points faibles** : trois capteurs, **rouge** (grande parabole), **bleu** et **vert** (petites paraboles) ; puis le limaçon, **violet**.
- **Les paraboles** : elles réfléchissent et concentrent l'onde sur leur capteur. Tirer dans le creux fait plus mal que viser le capteur de côté ; de dos, la parabole le protège.
- **Étapes** :
  1. Trois capteurs : l'anneau est fermé.
  2. Chaque capteur cassé la rend sourde à sa couleur et fait tomber un tiers de l'anneau.
  3. Anneau ouvert : le limaçon n'est sensible qu'au violet. Il faut tirer du rouge sur l'un des deux échangeurs de la salle, sous le bon angle.
- **Ce que le joueur doit comprendre** : c'est lui qui la guide ; et le violet se fabrique.

## Niveau

Niveaux 7 et 8. Première rencontre d'un boss avec le violet : l'échangeur est dans la salle, fixe, et il n'y a que lui à comprendre. Au niveau 8 : un seul échangeur, et elle répond deux fois.

## Pour l'intégrer

- **Existe déjà** : miroirs de forme quelconque, échangeur rouge vers violet (dans un mur, avec du terrain libre devant), violet, tirs réfléchis.
- **Manque** : un monstre en plusieurs parties ; tourner par quarts de tour ; retenir l'endroit du dernier tir ; un tir ennemi.
- **À mesurer** : l'effet de concentration. La grande parabole fait 114 cases, moins de deux longueurs d'onde du rouge (66) : le gain sera modeste. Les petites (44 cases) marchent bien pour le bleu (15), sans doute à peine pour le vert (36). Rien de cela n'a été essayé dans le jeu.
- Les capteurs bleu et vert font 13 cases, le minimum pour un boss.
- **À découper** : l'anneau en trois arcs, aux trois joints sombres. Il touche `v` par une ligne `o` : ces cases-là doivent laisser passer les ondes.
- Forme : 114 x 102 cases. Symétrique, sauf les couleurs des deux petits capteurs et la spirale.
