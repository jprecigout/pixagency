# Architecture

Pixagency est un serveur Rust unique qui expose une API REST, un flux temps réel SSE et l'interface web (HTML/CSS/JS embarqués dans le binaire). Il tourne dans un conteneur Docker.

Décisions associées : [ADR 0001](adr/0001-frontend-html-js-servi-par-axum.md) (interface), [ADR 0002](adr/0002-temps-reel-sse.md) (temps réel), [ADR 0003](adr/0003-image-docker-distroless.md) (image Docker), [ADR 0004](adr/0004-stockage-en-memoire-provisoire.md) (stockage), [ADR 0005](adr/0005-source-des-sessions-hooks-claude-code.md) (hooks Claude Code), [ADR 0006](adr/0006-interface-bureau-pixel-art.md) (interface en bureau pixel art).

## Architecture hexagonale

Le workspace Cargo est découpé en crates par responsabilité. Les dépendances pointent toujours vers le domaine.

```mermaid
flowchart TB
    server["pixagency-server<br/>(binaire, Composition Root)"]
    web["pixagency-web<br/>(axum : API, SSE, assets)"]
    app["pixagency-application<br/>(SessionService)"]
    domain["pixagency-domain<br/>(Session, ports)"]
    infra["pixagency-infrastructure<br/>(adaptateurs)"]

    server --> web
    server --> app
    server --> infra
    web --> app
    web --> domain
    app --> domain
    infra --> domain
```

| Crate | Rôle | Dépend de |
|---|---|---|
| `pixagency-domain` | Modèle métier (`Session`, `SessionStatus`, `SessionEvent`) et ports (`SessionRepository`, `Clock`). | aucune crate interne |
| `pixagency-application` | Port d'entrée `SessionUseCases` et son implémentation `SessionService` : orchestre le domaine, publie les événements. Traduit les hooks Claude Code (couche anticorruption `hook_translation`). | domaine |
| `pixagency-infrastructure` | Adaptateurs des ports : `InMemorySessionRepository`, `SystemClock`. | domaine |
| `pixagency-web` | Routes `axum`, jeton des routes d'écriture, réception des hooks, traduction des erreurs en HTTP, flux SSE, fichiers de l'interface. Ne connaît que le trait `SessionUseCases`. | application, domaine |
| `pixagency-server` | Point d'entrée : configuration, assemblage des dépendances, arrêt propre. | toutes |

Chaque couche dépend d'abstractions : le web reçoit un `Arc<dyn SessionUseCases>`, le service reçoit des `Arc<dyn SessionRepository>` et `Arc<dyn Clock>`. Seul le binaire connaît les types concrets et les assemble.

Les types du domaine portent aussi le format JSON de l'API (`serde`). C'est un raccourci assumé tant que l'API reste un reflet direct du modèle ; des DTO dans `pixagency-web` découpleront le contrat HTTP si les deux divergent.

## Modèle du domaine

```mermaid
classDiagram
    class Session {
        -SessionId id
        -SessionName name
        -SessionStatus status
        -DateTime updated_at
        +change_status(next, now) Result
        +rename(name, now)
    }
    class SessionRepository {
        <<trait>>
        +find_all() Vec~Session~
        +find_by_id(id) Option~Session~
        +save(session)
    }
    class Clock {
        <<trait>>
        +now() DateTime
    }
    class SessionUseCases {
        <<trait>>
        +list_sessions()
        +report_session(command)
        +subscribe() Receiver~SessionEvent~
    }
    class SessionService
    SessionService ..|> SessionUseCases
    SessionService --> SessionRepository
    SessionService --> Clock
    SessionService ..> Session
    InMemorySessionRepository ..|> SessionRepository
    SystemClock ..|> Clock
```

## Cycle de vie d'une session

```mermaid
stateDiagram-v2
    state Active {
        starting
        running
        waiting
    }
    state Ended {
        completed
        failed
    }
    [*] --> Active : création (statut quelconque)
    [*] --> Ended : création (statut quelconque)
    note right of Ended : Ended = session terminée
    Active --> Active : tout statut actif
    Active --> Ended : completed ou failed
    completed --> completed : même statut (idempotent)
    failed --> failed : même statut (idempotent)
    Ended --> Active : reprise
```

Une session peut être créée dans n'importe quel statut. Une session active (`starting`, `running`, `waiting`) peut passer à n'importe quel statut, y compris le même. Une session terminée (`completed`, `failed`) peut garder son statut (signalement répété) ou reprendre avec un statut actif, comme une session Claude Code après une erreur d'API ou un `--resume` (ADR 0005). Seul le passage direct `completed` ↔ `failed` est refusé (`409 Conflict` sur `PUT`, simplement journalisé pour un hook).

Les signalements sont sérialisés par un verrou dans `SessionService` : lecture, validation, enregistrement et publication forment une seule section critique, ce qui empêche deux requêtes simultanées de contourner une règle de transition.

## Flux d'un signalement

```mermaid
sequenceDiagram
    participant C as Client (hook, script…)
    participant W as pixagency-web
    participant S as SessionService
    participant R as SessionRepository
    participant N as Navigateur (SSE)
    C->>W: PUT /api/sessions/{id}
    W->>S: report_session(command)
    S->>R: find_by_id(id)
    R-->>S: Option<Session>
    S->>S: créer ou change_status()
    S->>R: save(session)
    S-->>N: SessionEvent (broadcast)
    S-->>W: Session
    W-->>C: 200 + JSON
```

## Réception des hooks Claude Code

```mermaid
flowchart LR
    CC[Claude Code] -- "POST /api/hooks<br/>Bearer" --> A[auth::require_token]
    A --> H[hooks::ingest]
    H -- HookEvent --> U[SessionUseCases::ingest_hook]
    U --> T["hook_translation<br/>(anticorruption)"]
    T -- statut ou ignoré --> U
    U --> R[(SessionRepository)]
    U -- SessionEvent --> SSE[/api/events/]
```

L'endpoint répond toujours `204` à un événement lisible, même ignoré ou refusé : Pixagency ne doit jamais perturber la session qu'il observe.

## Arrêt propre

Un `CancellationToken` (annulation coopérative) partagé arrête à la fois le serveur HTTP et les flux SSE ouverts. Sans lui, `docker stop` attendrait la fin des connexions SSE avant de tuer le processus.

## Limites actuelles

- Stockage en mémoire : les sessions sont perdues au redémarrage (ADR 0004).
- Authentification par un jeton unique partagé (`PIXAGENCY_TOKEN`), sans comptes ni révocation fine.
