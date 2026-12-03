# ADR 0001 — Interface en HTML/JS natif servie par Axum

- **Statut** : accepté
- **Date** : 2026-12-03

## Contexte

Pixagency affiche l'état des sessions Claude dans une interface web. Le serveur est écrit en Rust et doit servir lui-même l'interface, le tout dans un seul conteneur Docker. L'interface de départ reste simple : une liste de sessions et leur statut.

## Options

1. **HTML/CSS/JS natif servi par Axum** : aucun outil de build front, un seul binaire.
2. **React (Vite) compilé puis servi par Axum** : écosystème riche, mais chaîne Node dans le build et plus de complexité.
3. **Templates serveur (Askama) + htmx** : peu de JS, mais rendu couplé au serveur.

## Décision

Option 1. `axum` sert l'API (`/api/...`) et les fichiers statiques de l'interface. Le JavaScript est écrit en modules ES natifs, sans framework ni bundler. Les assets sont embarqués dans le binaire pour la production.

Le front ne communique avec le serveur que par l'API documentée dans `docs/api.md` : c'est ce contrat qui permettra de remplacer l'interface par React sans toucher au serveur.

```mermaid
flowchart LR
    B[Navigateur] -- "GET / (HTML, CSS, JS)" --> W
    B -- "API JSON /api/..." --> W
    subgraph C[Conteneur Docker]
        W[Crate web : routes axum] --> A[Crate application]
        A --> D[Crate domaine]
        I[Crate infrastructure] -. implémente les ports .-> D
    end
```

## Conséquences

- Build simple : seulement `cargo`, image Docker légère.
- Gestion de l'état et des composants à la main : à surveiller.
- **Déclencheur de révision** : si l'interface a besoin d'un état partagé complexe ou de nombreux composants réutilisés, un nouvel ADR évaluera le passage à React (option 2).
- Le transport temps réel (SSE ou WebSocket) fera l'objet d'un ADR séparé.
