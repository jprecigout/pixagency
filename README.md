# Pixagency

Application de supervision des sessions Claude : un serveur Rust (`axum`) reçoit l'état des sessions et l'affiche en temps réel dans une interface web.

## Lancer

```bash
docker compose up --build
```

Puis ouvrir http://localhost:8080.

Signaler une session à la main (les sessions Claude Code se signalent seules, voir ci-dessous) :

```bash
curl -X PUT http://localhost:8080/api/sessions/demo-1 \
  -H "Authorization: Bearer $PIXAGENCY_TOKEN" \
  -H 'content-type: application/json' \
  -d '{"name":"Ma session","status":"running"}'
```

## Brancher Claude Code

Voir [docs/hooks.md](docs/hooks.md) : un bloc `hooks` à copier dans `~/.claude/settings.json`, et un jeton `PIXAGENCY_TOKEN` partagé avec le serveur.

## Développer

```bash
cargo run --bin pixagency     # serveur sur 0.0.0.0:8080 (PIXAGENCY_ADDR pour changer)
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test --workspace
```

En mode debug, les fichiers de `crates/web/assets/` sont relus depuis le disque : il suffit de recharger la page après une modification.

## Documentation

- [Architecture](docs/architecture.md)
- [API](docs/api.md)
- [Design patterns](docs/patterns.md)
- [Décisions (ADR)](docs/adr/)

Les règles de contribution sont dans [CLAUDE.md](CLAUDE.md).
