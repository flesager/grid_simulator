# Carcinos, le crabe de Lerne

![Carcinos, le crabe de Lerne](concept.png)

## Idée

Un crabe géant qui se cache derrière ses deux pinces bleues. Sans elles, sa carapace s'ouvre et montre son dos vert.

## Inspiration

Mythe grec : pendant le combat d'Héraclès contre l'Hydre de Lerne, un crabe énorme sort du marais et lui mord le pied ; Héraclès le tue (Apollodore, *Bibliothèque*, II, 5, 2). Une autre tradition ajoute qu'Héra le place dans le ciel : c'est la constellation du Cancer, dont les étoiles sont dessinées sur son dos.

De moi : les pinces comme bouclier, la carapace qui s'ouvre, les couleurs. Le crabe géant est un motif très courant dans les jeux ; celui-ci part d'un crabe réel vu de dessus et du mythe, pas d'un personnage existant.

## Combat

- **Déplacement** : en crabe, de côté seulement, toujours face au joueur. Lent, avec de courtes accélérations.
- **Attaque** : il pince droit devant lui quand le joueur est trop près ; les pinces s'ouvrent une seconde avant.
- **Points faibles** : les deux pinces, **bleues** ; puis le dos, **vert**. Le reste est une armure qui réfléchit.
- **Étapes** :
  1. Deux pinces : le dos est fermé par l'armure, rien ne l'atteint.
  2. Une pince en moins : il ne garde plus que l'autre côté, et va plus vite.
  3. Plus de pinces : le bord avant de la carapace tombe et le dos vert est à découvert.
- **Ce que le joueur doit comprendre** : une partie, une couleur ; ce qui est enfermé dans l'armure est à l'abri jusqu'à ce qu'elle tombe.

## Niveau

Niveaux 1 et 2. Deux couleurs, une seule idée, de grandes cibles. C'est la leçon qui sert à tous les autres boss. Au niveau 2 : il pince plus vite, ou les pinces se referment entre deux attaques.

## Pour l'intégrer

- **Existe déjà** : formes quelconques, couleurs, armure (décor), mouvement de va-et-vient (`patrolling`).
- **Manque** : un monstre fait de plusieurs structures qui bougent ensemble ; une armure qui disparaît quand d'autres parties sont cassées ; l'attaque au contact d'une partie.
- **À découper** : dans `shape.txt`, `#` est d'un seul bloc. Il faut séparer le bord avant de la carapace (entre les deux bras), qui doit tomber.
- Forme : 126 x 95 cases, symétrique.
