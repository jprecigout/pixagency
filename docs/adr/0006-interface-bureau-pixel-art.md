# ADR 0006 — Interface en bureau pixel art dessiné sur canvas

- **Statut** : accepté
- **Date** : 2026-12-03

## Contexte

La première interface affichait les sessions sous forme de cartes. On veut voir d'un coup d'œil qui travaille et qui attend, avec une interface plus vivante : un bureau en pixel art où chaque session Claude est un personnage assis à son poste. La stack reste celle de l'ADR 0001 (HTML/CSS/JS natif servi par `axum`, sans framework ni bundler).

## Options

1. **Canvas 2D avec sprites dessinés en code** : rendu net à l'échelle entière (`image-rendering: pixelated`), animations simples, aucun fichier image ni dépendance.
2. **DOM + CSS** (un `div` par pixel ou des `box-shadow`) : lourd dès quelques dizaines de personnages, animations difficiles.
3. **Moteur de jeu** (Phaser, PixiJS) : puissant, mais dépendance lourde et bundler, contraire à l'ADR 0001.

## Décision

Option 1, avec ces choix :

- **Sprites originaux dessinés en code** (`sprites.js`), pixel par pixel, mis en cache dans des canvas hors écran (pattern Flyweight). L'apparence de chaque personnage (cheveux, peau, vêtement) est dérivée d'un hachage de l'identifiant de session : stable d'un chargement à l'autre.
- **Un état visuel par statut** (`STATUS_RENDERERS` dans `office.js`) :

  | Statut | Personnage | Écran | Bulle |
  |---|---|---|---|
  | `starting` | assis | barre de chargement | `…` |
  | `running` | tape au clavier | lignes de code qui défilent | aucune |
  | `waiting` | bras levés | curseur qui clignote | `!` qui rebondit |
  | `failed` | tête baissée | écran rouge | `✗` |
  | `completed` | parti (chaise vide, bureau atténué) | éteint | `✓` |

- **Boucle de jeu** (`requestAnimationFrame`) qui ne redessine que si l'image d'animation (320 ms), les données ou la taille changent ; en pause quand l'onglet est caché ; image fixe si `prefers-reduced-motion`.
- **Échelle entière** : un pixel logique vaut 2, 3 ou 4 pixels CSS selon la largeur, arrondi au pixel physique.
- **Noms des sessions en HTML** par-dessus le canvas (boutons positionnés en pourcentage) : texte net à toute échelle, focus clavier et lecture d'écran ; le statut y est écrit en texte masqué. Police pixel *Press Start 2P* embarquée (licence OFL, `fonts/OFL-press-start-2p.txt`) : aucune requête externe, compatible avec la CSP `default-src 'self'`. Le fichier `press-start-2p.woff2` est le sous-ensemble latin tel que publié par Google Fonts et redistribué par le paquet npm `@fontsource/press-start-2p` (v5), **non modifié** : seul le nom du fichier change, ce qui n'en fait pas une version modifiée au sens de l'OFL.
- **Patterns** : Flyweight (cache des sprites), Strategy sélectionnée par statut (`STATUS_RENDERERS`), Game Loop, Observer (bureau, liste et compteurs abonnés au même store), Event Delegation (étiquettes) ; détail dans [`docs/patterns.md`](../patterns.md).
- **Focus préservé** : les boutons d'étiquette sont réutilisés par identifiant de session et l'infobulle ouverte est rafraîchie, si bien qu'une mise à jour en direct ne fait perdre ni le focus clavier ni l'infobulle.
- **Vue liste** conservée comme alternative accessible, accessible par un bouton ; le choix est mémorisé dans le navigateur.

```mermaid
flowchart LR
    API[api.js<br/>Adapter] --> M[main.js<br/>Composition Root]
    M --> S[SessionStore<br/>Observer]
    S --> O[OfficeView<br/>canvas + étiquettes]
    S --> L[view.js<br/>liste + compteurs]
    O --> SP[sprites.js<br/>Flyweight]
    O --> R[STATUS_RENDERERS<br/>Strategy par statut]
    O --> T[labels.js<br/>textes partagés]
    L --> T
```

## Conséquences

- Ajouter un statut demande une entrée dans `STATUS_RENDERERS`, une couleur et éventuellement un sprite.
- Le canvas n'est pas lisible par les lecteurs d'écran : son `aria-label` résume les compteurs, et les boutons d'étiquette et la vue liste donnent le détail.
- Avec beaucoup de sessions terminées, le bureau s'allonge : un filtre ou un archivage des sessions terminées pourra s'imposer.
- Si l'interface se complexifie (navigation, zones, déplacements des personnages), l'ADR 0001 prévoit d'évaluer React ; un moteur de jeu serait alors à reconsidérer.
