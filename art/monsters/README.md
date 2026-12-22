# Les monstres

Dessins de boss et d'ennemis pour le jeu, à choisir puis à intégrer. Rien
n'est encore dans le jeu.

![Tous les monstres](sheet.png)

## Boss

Deux par paire de niveaux, pour varier.

| Monstre | Origine | Niveaux | Couleurs, dans l'ordre | Tirs | En une ligne |
|---|---|---|---|---|---|
| [Carcinos](boss-carcinos/monster.md) ([en](boss-carcinos/monster.en.md)) | Grèce | 1-2 | bleu, vert | non | Un crabe caché derrière ses pinces |
| [Le Bonnacon](boss-bonnacon/monster.md) ([en](boss-bonnacon/monster.en.md)) | Bestiaires du Moyen Âge | 1-2 | bleu, vert | boules de feu bleues | Un taureau qui fuit et tire derrière lui |
| [Ammout](boss-ammout/monster.md) ([en](boss-ammout/monster.en.md)) | Égypte | 3-4 | vert et rouge à égalité, bleu | non | La Dévoreuse, qui pèse les coups |
| [Le Filet fantôme](boss-filet-fantome/monster.md) ([en](boss-filet-fantome/monster.en.md)) | Thème contemporain | 3-4 | bleu, vert, rouge | bouées bleues, bouteilles vertes | Pour toucher sa poche, il faut entrer dans sa gueule |
| [L'Aigle du bout du ciel](boss-aigle-du-ciel/monster.md) ([en](boss-aigle-du-ciel/monster.en.md)) | Pays nordiques | 5-6 | bleu, vert, rouge | rafale qui pousse | L'aigle du vent, à prendre par derrière ou par rebond |
| [Le Sampo](boss-sampo/monster.md) ([en](boss-sampo/monster.en.md)) | Finlande | 5-6 | les trois, dans l'ordre choisi | sel bleu, farine verte, monnaie rouge | Un moulin dont chaque meule ne casse que pendant qu'elle moud |
| [La Grande Oreille](boss-grande-oreille/monster.md) ([en](boss-grande-oreille/monster.en.md)) | Thème contemporain | 7-8 | rouge, bleu, vert, puis violet | onde vers le dernier bruit | Une station d'écoute qui répond au bruit des tirs |
| [Bakunawa](boss-bakunawa/monster.md) ([en](boss-bakunawa/monster.en.md)) | Philippines | 7-8 | bleu, vert, rouge, puis violet | croissants bleus et verts, vague qui pousse | Six lunes à faire rendre, la septième sert d'échangeur |
| [Houmbaba](boss-houmbaba/monster.md) ([en](boss-houmbaba/monster.en.md)) | Mésopotamie | 9-10 | bleu, vert, rouge, violet | onde tout autour | Sept éclats à prendre dans l'ordre, qui deviennent des échangeurs |
| [Ullikummi](boss-ullikummi/monster.md) ([en](boss-ullikummi/monster.en.md)) | Hittites | 9-10 | rouge, puis violet | éclats bleus et verts, vague qui pousse | Un géant de pierre qui grandit : casser le neuf avant qu'il durcisse |

### Les tirs, une règle commune

- Un **projectile** est un petit corps de couleur (6 à 11 cases) qui vole
  vers le joueur : une onde de sa couleur le casse en vol, ou on l'évite. Un
  projectile blanc ne casse pas. Chaque boss a les siens, dessinés dans son
  `concept.svg`, jamais dans `shape.txt`.
- Une **grande vague** pâle pousse le vaisseau et ne blesse pas.
- Les ondes ne blessent jamais. Les fiches de la Grande Oreille et de
  Houmbaba, plus anciennes, parlent d'une onde sans dire son effet : elle
  devrait pousser, elle aussi, ou devenir un projectile.

## Ennemis

| Monstre | Origine | Niveaux | Taille | Couleurs | En une ligne |
|---|---|---|---|---|---|
| [Kama-itachi](enemy-kama-itachi/monster.md) ([en](enemy-kama-itachi/monster.en.md)) | Japon | 1-10 | 11, passe partout | bleu, ou rouge, ou vert | Trois belettes : l'une pousse, l'autre coupe, la dernière soigne |
| [Ahuizotl](enemy-ahuizotl/monster.md) ([en](enemy-ahuizotl/monster.en.md)) | Mexique aztèque | 3-8 | 15, passages larges | bleu, vert | Sa main attrape le vaisseau |
| [L'Œil de Balor](enemy-oeil-de-balor/monster.md) ([en](enemy-oeil-de-balor/monster.en.md)) | Irlande | 4-9 | 30 x 25, fixe | rouge | Fragile seulement quand il regarde |
| [L'œuf de Kochtcheï](enemy-oeuf-de-kochtchei/monster.md) ([en](enemy-oeuf-de-kochtchei/monster.en.md)) | Russie | 5-10 | 15, passages larges | rouge, vert, bleu | Des boîtes emboîtées, une couleur chacune |

## Les règles communes

- Blanc : réfléchit et ne casse jamais. Bleu clair : miroir. Une couleur
  vive : casse à cette couleur-là. Les lignes claires sur les parties de
  couleur, dans les dessins, rappellent les ondes qui les font vibrer.
- Une partie entourée d'armure est à l'abri. L'armure s'ouvre ou tombe par
  morceaux quand d'autres parties cassent : c'est ce qui fait les étapes.
- `o` est un trait dessiné, sans effet : ces cases ne doivent pas arrêter
  les ondes.

## Dans chaque dossier

- `concept.svg` et `concept.png` : le dessin, avec le vaisseau du joueur à
  la même échelle ;
- `shape.txt` et `shape.png` : la forme dans les cases du jeu ;
- `monster.md` (français) et `monster.en.md` (anglais) : la fiche.

`python3 art/monsters/render.py` refait les images et vérifie les formes.
