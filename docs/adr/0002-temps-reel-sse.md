# ADR 0002 — Mises à jour temps réel par Server-Sent Events (SSE)

- **Statut** : accepté
- **Date** : 2026-12-03

## Contexte

L'interface doit refléter en direct les changements d'état des sessions Claude (démarrage, en cours, en attente, terminée, erreur). Le flux est essentiellement **unidirectionnel** : le serveur informe le navigateur. Les actions de l'utilisateur, rares, passent par l'API REST.

## Options

1. **SSE** (`text/event-stream`) : HTTP standard, `EventSource` natif dans le navigateur avec reconnexion automatique, support direct dans `axum` (`axum::response::sse`), transparent pour un reverse proxy (Caddy).
2. **WebSocket** : bidirectionnel, mais protocole à part, reconnexion et heartbeat à coder à la main, plus de code des deux côtés.
3. **Polling** : simple mais latence et requêtes inutiles.

## Décision

Option 1 : SSE sur `GET /api/events`. Chaque changement de session publie un `SessionEvent` sur un canal `tokio::sync::broadcast` interne à `SessionService` (pattern Observer) ; chaque connexion SSE s'y abonne. Le flux commence par un événement `resync`, pour que le client recharge la liste après chaque (re)connexion sans rien manquer.

```mermaid
sequenceDiagram
    participant N as Navigateur
    participant W as Web (axum)
    participant S as SessionService
    participant B as broadcast::Sender (interne à SessionService)
    N->>W: GET /api/events (EventSource)
    W->>S: subscribe()
    S-->>W: Receiver
    W-->>N: event: resync
    N->>W: GET /api/sessions
    Note over S,B: Une session change d'état
    S->>B: send(SessionEvent)
    B-->>W: SessionEvent
    W-->>N: event: session (JSON)
```

## Conséquences

- Pas de dépendance côté front ; seul le cas où `EventSource` abandonne après une erreur HTTP demande une reconnexion manuelle (délai exponentiel dans `api.js`).
- À l'arrêt du serveur, un `CancellationToken` ferme les flux SSE pour ne pas bloquer l'arrêt propre.
- Si le navigateur doit un jour envoyer un flux continu au serveur, un nouvel ADR réévaluera WebSocket.
- Un client trop lent perd des événements (`broadcast` borné) : il recharge alors la liste complète via `GET /api/sessions`.
