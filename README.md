# Pixagency

Application de supervision des sessions Claude : un serveur Rust (`axum`) reçoit l'état des sessions et l'affiche en temps réel dans un bureau en pixel art, où chaque session est un personnage à son poste.

![Le bureau Pixagency](docs/images/bureau.png)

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

## Configuration

Variables d'environnement lues au démarrage du serveur :

| Variable | Rôle | Défaut |
|---|---|---|
| `PIXAGENCY_ADDR` | Adresse d'écoute | `0.0.0.0:8080` |
| `PIXAGENCY_TOKEN` | Jeton exigé par les routes d'écriture (hooks, `PUT`) | aucun : écriture ouverte |
| `PIXAGENCY_BANNER` | Bannière de démarrage ; `off`, `0`, `false` ou `no` la masquent | affichée |
| `NO_COLOR` | Désactive les couleurs de la bannière ([no-color.org](https://no-color.org)) ; `TERM=dumb` aussi | couleurs dans un terminal |
| `RUST_LOG` | Niveau des logs | `info` |

Au démarrage, le serveur affiche une bannière avec le logo, la version, l'adresse de l'interface et l'état du jeton. Elle est en couleur dans un terminal et en texte brut ailleurs (`docker logs`, fichiers).

## Documentation

- [Architecture](docs/architecture.md)
- [API](docs/api.md)
- [Design patterns](docs/patterns.md)
- [Décisions (ADR)](docs/adr/)

Les règles de contribution sont dans [CLAUDE.md](CLAUDE.md).

## Crédits

- Police [Press Start 2P](https://fonts.google.com/specimen/Press+Start+2P) de CodeMan38, sous licence SIL Open Font License 1.1 ([`crates/web/assets/fonts/OFL.txt`](crates/web/assets/fonts/OFL.txt)).
- Sprites du bureau dessinés pour Pixagency, directement en code (`crates/web/assets/js/sprites.js`).
