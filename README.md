<p align="center"><img src="docs/images/logo.png" alt="Pixagency, vos agents IA au travail" width="480"></p>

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

## Documentation

- [Architecture](docs/architecture.md)
- [API](docs/api.md)
- [Design patterns](docs/patterns.md)
- [Décisions (ADR)](docs/adr/)

Les règles de contribution sont dans [CLAUDE.md](CLAUDE.md).

## Crédits

- Police [Press Start 2P](https://fonts.google.com/specimen/Press+Start+2P) de CodeMan38, sous licence SIL Open Font License 1.1 ([`crates/web/assets/fonts/OFL.txt`](crates/web/assets/fonts/OFL.txt)).
- Sprites du bureau dessinés pour Pixagency, directement en code (`crates/web/assets/js/sprites.js`).
- Logo pixel art dessiné pour Pixagency : grille de pixels dans [`tools/gen_logo.py`](tools/gen_logo.py), qui génère `crates/web/assets/logo.svg` (`python3 tools/gen_logo.py crates/web/assets/logo.svg`) ; les versions PNG (icône iOS, image du README) se régénèrent avec `python3 tools/render_logo_png.py`.
