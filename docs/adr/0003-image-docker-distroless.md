# ADR 0003 — Image Docker multi-stage avec runtime distroless

- **Statut** : accepté
- **Date** : 2026-12-03

## Contexte

Pixagency doit tourner dans Docker. Le binaire embarque déjà l'interface : l'image n'a besoin que de lui et de la libc.

## Options

1. **Runtime `gcr.io/distroless/cc-debian12:nonroot`** : glibc et certificats, ni shell ni gestionnaire de paquets, utilisateur non-root fourni.
2. **Runtime `debian:bookworm-slim`** : outils de débogage disponibles, mais surface d'attaque plus large et image plus lourde.
3. **Binaire statique musl sur `scratch`** : image minimale, mais compilation croisée et allocateur musl plus lent.

## Décision

Option 1, avec une étape de build sur une version de Rust épinglée (`rust:1.97-slim-bookworm`) et des caches BuildKit pour le registre Cargo et `target/`. Le conteneur tourne en `nonroot` ; `docker-compose.yml` ajoute `read_only`, `cap_drop: [ALL]` et `no-new-privileges`.

```mermaid
flowchart LR
    S[Sources + Cargo.lock] --> B["Étape build<br/>rust:1.97-slim-bookworm<br/>cargo build --release --locked"]
    B -- binaire pixagency --> R["Étape runtime<br/>distroless/cc-debian12:nonroot"]
```

## Conséquences

- Pas de shell dans le conteneur : pas de `HEALTHCHECK` à base de `curl` ; la sonde se fait depuis l'extérieur (`GET /api/health`).
- Monter la version de Rust demande de modifier le `Dockerfile`.
- Passage à musl/`scratch` possible plus tard sans changer le code.
