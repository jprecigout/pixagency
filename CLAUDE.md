# Pixagency

Application de supervision des sessions Claude. Un **serveur Rust** unique collecte l'état des sessions et **sert lui-même l'interface graphique** (web). L'ensemble tourne dans **Docker**.

## Langues

- **Code en anglais** : identifiants, noms de fichiers, commentaires dans le code, messages de log, messages d'erreur.
- **Tout le reste en français** : documentation (`docs/`), messages de commit (description), descriptions de PR, revues de code, échanges.

## Architecture cible

- Serveur : Rust stable, `tokio` + `axum` ; il expose l'API **et** sert les assets de l'interface (embarqués dans le binaire).
- Interface : HTML/CSS/JavaScript natif (sans framework), servi par `axum` (voir `docs/adr/0001-frontend-html-js-servi-par-axum.md`). Passage à React seulement si la complexité le justifie, via un nouvel ADR.
- Déploiement : image Docker multi-stage (build `rust` → runtime minimal, utilisateur non-root), orchestrée par `docker-compose.yml`.
- Organisation : workspace Cargo découpé en crates par responsabilité (domaine, application, infrastructure, web). Le domaine ne dépend d'aucune crate d'infrastructure.

## Découplage

Le découplage est la règle structurante du projet :

- Chaque module dépend d'**abstractions** (traits), jamais d'implémentations concrètes d'un autre module.
- Injection des dépendances par construction (constructeurs recevant des traits, `Arc<dyn Trait>` ou génériques).
- Architecture hexagonale : le domaine définit les ports (traits), l'infrastructure fournit les adaptateurs.
- API publique de chaque crate minimale (`pub(crate)` par défaut, `pub` seulement pour le contrat).

## Design patterns

Favoriser les design patterns reconnus (Repository, Strategy, Observer, Builder, Adapter, Facade, State, Newtype, RAII, Typestate…) quand ils simplifient ou découplent.

Chaque pattern utilisé est **documenté** dans `docs/` :

- Le nom exact du pattern, où il est appliqué (fichier / type), et pourquoi il a été choisi.
- Le registre central est `docs/patterns.md` (un tableau : pattern, emplacement, justification) ; tout ajout de pattern dans le code met ce registre à jour dans le même commit.
- Dans le code, le commentaire de doc du type concerné nomme le pattern (`/// Implements the Repository pattern for ...`).

## Commentaires obligatoires

Tout le code est commenté :

- Chaque élément public (`pub` fn, struct, enum, trait, module) porte un commentaire de doc `///` ; chaque crate et module un `//!` décrivant son rôle.
- Les fonctions publiques documentent `# Errors`, `# Panics` (si applicable) et un `# Examples` quand c'est pertinent.
- Les blocs non triviaux portent un commentaire `//` expliquant le **pourquoi**, pas le quoi.
- Activer `#![warn(missing_docs)]` dans chaque crate.

## Best practices Rust

- Formatage : `rustfmt` (config dans `rustfmt.toml`). `cargo fmt --all` avant chaque commit.
- Lint : `cargo clippy --all-targets --all-features -- -D warnings`, zéro warning.
- Erreurs : `thiserror` dans les bibliothèques, `anyhow` uniquement dans le binaire ; `Result` propagé avec `?`. `unwrap()` / `expect()` réservés aux tests et aux invariants justifiés par un commentaire.
- Pas de `unsafe` sauf ADR dédié.
- Types forts (Newtype) plutôt que primitives nues ; états invalides rendus non représentables.
- Emprunts plutôt que clones ; `async` sans blocage (`spawn_blocking` pour le travail CPU/IO bloquant).
- Logs via `tracing`.
- Tests : unitaires à côté du code (`#[cfg(test)]`), intégration dans `tests/`. Les adaptateurs sont testés via leurs traits (mocks/fakes).
- Dépendances : `cargo audit` et `cargo deny` propres.

## Documentation

Toute la documentation vit dans `docs/`, en français :

- `docs/architecture.md` : vue d'ensemble, crates, flux de données.
- `docs/patterns.md` : registre des design patterns.
- `docs/adr/NNNN-titre.md` : décisions d'architecture (contexte, décision, conséquences).
- `docs/api.md` : endpoints exposés par le serveur.

**Tous les diagrammes sont en Mermaid** (blocs ```` ```mermaid ````), directement dans les fichiers Markdown : architecture (`flowchart`), interactions (`sequenceDiagram`), modèles (`classDiagram`), états (`stateDiagram-v2`).

## Workflow de commit

Chaque commit suit cette séquence, dans l'ordre :

1. `cargo fmt --all`
2. `cargo clippy --all-targets --all-features -- -D warnings`
3. `cargo test --workspace`
4. **Revue de code** : faire relire les changements par l'agent `rust-senior-developer` (code Rust), `frontend-developer` (interface) et `software-architect` (si la structure, les dépendances entre crates ou un pattern changent). La revue vérifie : best practices Rust, découplage, commentaires présents, patterns documentés dans `docs/patterns.md`, diagrammes Mermaid à jour.
5. Corriger chaque remarque bloquante, puis relancer les étapes 1 à 3.
6. Commiter seulement quand la revue est approuvée.

### Conventional Commits

Format : `<type>(<scope>): <description>`

- Types : `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`.
- Scope : la crate ou la zone touchée (`server`, `domain`, `web`, `docker`, `docs`…).
- Description en français, à l'impératif, sans majuscule initiale ni point final.
- Changement cassant : `!` après le scope et pied `BREAKING CHANGE:`.
- Exemple : `feat(server): ajouter l'endpoint de liste des sessions`

## Commandes

```bash
cargo fmt --all                     # formater
cargo clippy --all-targets -- -D warnings
cargo test --workspace
docker compose up --build           # lancer l'application
```

## Agents

- `software-architect` : conception, découpage en crates, ADR, choix des patterns, diagrammes.
- `rust-senior-developer` : implémentation et revue du code Rust.
- `frontend-developer` : interface graphique servie par le serveur.
