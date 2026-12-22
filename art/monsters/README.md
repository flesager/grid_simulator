# Les monstres

Dessins de boss et d'ennemis pour le jeu, à choisir puis à intégrer. Rien
n'est encore dans le jeu.

![Tous les monstres](sheet.png)

## Boss

| Monstre | Origine | Niveaux | Couleurs, dans l'ordre | En une ligne |
|---|---|---|---|---|
| [Carcinos](boss-carcinos/monster.md) ([en](boss-carcinos/monster.en.md)) | Grèce | 1-2 | bleu, vert | Un crabe caché derrière ses pinces |
| [Ammout](boss-ammout/monster.md) ([en](boss-ammout/monster.en.md)) | Égypte | 3-4 | vert et rouge à égalité, bleu | La Dévoreuse, qui pèse les coups |
| [Hresvelg](boss-hresvelg/monster.md) ([en](boss-hresvelg/monster.en.md)) | Pays nordiques | 5-6 | bleu, vert, rouge | L'aigle du vent, à prendre par derrière ou par rebond |
| [La Grande Oreille](boss-grande-oreille/monster.md) ([en](boss-grande-oreille/monster.en.md)) | Thème contemporain | 7-8 | rouge, bleu, vert, puis violet | Une station d'écoute qui répond au bruit des tirs |
| [Houmbaba](boss-houmbaba/monster.md) ([en](boss-houmbaba/monster.en.md)) | Mésopotamie | 9-10 | bleu, vert, rouge, violet | Sept éclats à prendre dans l'ordre, qui deviennent des échangeurs |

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
