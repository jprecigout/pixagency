# ADR 0004 — Stockage des sessions en mémoire (provisoire)

- **Statut** : accepté (provisoire)
- **Date** : 2026-12-03

## Contexte

Le squelette doit fonctionner de bout en bout avant de savoir comment les sessions Claude signalent leur état et quel historique on veut garder.

## Options

1. **En mémoire** (`InMemorySessionRepository`) : aucune dépendance, état perdu au redémarrage.
2. **SQLite** (`sqlx`) : persistant et léger, mais schéma et migrations à figer trop tôt.
3. **PostgreSQL** : surdimensionné pour un seul serveur domestique.

## Décision

Option 1 pour l'instant. Le port `SessionRepository` isole le choix : un adaptateur persistant le remplacera dans `pixagency-infrastructure` et dans la racine de composition, sans toucher au domaine, à l'application ni au web.

```mermaid
flowchart LR
    S[SessionService] --> P{{SessionRepository}}
    M[InMemorySessionRepository] -. implémente .-> P
    Q["SqliteSessionRepository<br/>(futur)"] -. implémente .-> P
```

## Conséquences

- Redémarrer le conteneur vide la liste ; les clients doivent re-signaler leurs sessions.
- À réviser avec l'ADR sur la source des données de sessions.
