# ADR 0005 — Les sessions sont signalées par les hooks HTTP de Claude Code

- **Statut** : accepté
- **Date** : 2026-12-03

## Contexte

Pixagency doit connaître l'état de chaque session Claude Code : démarrée, en train de travailler, en attente de l'utilisateur, terminée. Claude Code déclenche des *hooks* à chaque étape d'une session. Un hook peut être une commande shell ou une requête HTTP (`"type": "http"`) : Claude Code envoie alors en `POST` le JSON de l'événement (`session_id`, `cwd`, `hook_event_name`, champs propres à l'événement). Un échec (statut non-2xx, connexion refusée) n'est pas bloquant par défaut.

## Options

1. **Hook HTTP vers un endpoint dédié qui reçoit l'événement brut** : aucun script à installer, la traduction événement → statut vit dans le serveur, testée et versionnée.
2. **Hook `command` (script `curl`) qui appelle `PUT /api/sessions/{id}`** : la traduction vit dans un script à déployer sur chaque machine ; dépend de `curl`/`jq`.
3. **Lecture des fichiers de transcript** (`transcript_path`) : le serveur devrait avoir accès au disque de chaque machine ; inapplicable aux sessions cloud.

## Décision

Option 1. Le serveur expose `POST /api/hooks`, qui reçoit le JSON d'un hook Claude Code tel quel. Une couche anticorruption (`crates/application/src/hook_translation.rs`) traduit le vocabulaire de Claude Code vers le domaine :

| Événement Claude Code | Statut |
|---|---|
| `SessionStart` | `starting` |
| `UserPromptSubmit`, `PostToolUse`, `PostToolUseFailure` | `running` |
| `PermissionRequest`, `Stop` | `waiting` |
| `Notification` de type `permission_prompt`, `idle_prompt` ou `elicitation_dialog` | `waiting` |
| `StopFailure` | `failed` |
| `SessionEnd` | `completed` |
| tout autre événement | ignoré |

**Placement de la traduction** : la couche anticorruption vit dans `pixagency-application` (cas d'usage `ingest_hook`), pas dans l'adaptateur web. En hexagonal strict, l'adaptateur d'entrée traduirait lui-même puis appellerait `report_session`. Ce choix est écarté pour l'instant : les règles de traduction (quel événement change quel statut, nom affiché, refus non bloquant) sont des règles métier du suivi de session, testées sans HTTP, et un futur second adaptateur (par exemple une ligne de commande qui rejoue des hooks) les réutiliserait. Le domaine, lui, ne voit jamais le vocabulaire de Claude Code.

`Stop` signifie que Claude a fini son tour et attend l'utilisateur : la session reste ouverte, d'où `waiting`. Le nom affiché est le dossier de travail suivi des 8 premiers caractères de l'identifiant (`pixagency · 1a2b3c4d`), pour distinguer deux sessions du même projet.

Seul `PostToolUse` est écouté dans la boucle d'outils (pas `PreToolUse`) : il suffit pour repasser en `running` après une permission accordée, et chaque hook HTTP ajoute un aller-retour réseau au tour de Claude.

**Ne jamais gêner Claude** : l'endpoint répond `204` sans corps dès que le JSON est lisible, même si l'événement est ignoré ou si la transition est refusée (simplement journalisée). Le hook est configuré avec un `timeout` court (3 s).

**Cycle de vie** : une session terminée peut reprendre (`StopFailure` puis nouveau prompt, ou `SessionEnd` puis reprise avec `--resume`). La règle devient : depuis un statut terminal, on peut garder le même statut ou repasser à n'importe quel statut actif ; seul le passage direct d'un statut terminal à l'autre (`completed` ↔ `failed`) est refusé. Risque accepté : un hook arrivé en retard après `SessionEnd` ferait repasser la session en `running` ; Claude Code attend la réponse de chaque hook avant de continuer, ce qui rend ce cas improbable.

**Signalements sans changement** : quand ni le statut ni le nom ne changent (rafale de `PostToolUse`), rien n'est enregistré ni diffusé, pour ne pas inonder le flux SSE. `updated_at` est donc l'heure du dernier changement, pas de la dernière activité.

**Authentification** : si la variable `PIXAGENCY_TOKEN` est définie, les routes d'écriture (`POST /api/hooks`, `PUT /api/sessions/{id}`) exigent `Authorization: Bearer <jeton>`. Le hook HTTP transmet ce jeton via `headers` et `allowedEnvVars`. Les routes de lecture restent ouvertes.

```mermaid
sequenceDiagram
    participant CC as Claude Code
    participant W as pixagency-web
    participant T as Traduction (anticorruption)
    participant S as SessionService
    participant N as Navigateur
    CC->>W: POST /api/hooks (JSON de l'événement, Bearer)
    W->>W: vérifie le jeton
    W->>S: ingest_hook(HookEvent)
    S->>T: statut pour cet événement ?
    T-->>S: Some(waiting) ou None
    S->>S: applique la transition (verrou)
    S-->>N: SessionEvent (SSE)
    W-->>CC: 204 No Content
```

## Conséquences

- Installation : un bloc `hooks` dans `~/.claude/settings.json` de chaque machine (exemple dans `hooks/claude-settings.example.json`, guide dans `docs/hooks.md`).
- Les sessions cloud (lancées depuis le téléphone ou claude.ai/code) exécutent leurs hooks dans le cloud et **ne lisent pas** `~/.claude/settings.json` : le bloc `hooks` doit être commité dans le `.claude/settings.json` du dépôt, le serveur doit être joignable depuis Internet en HTTPS, son domaine autorisé dans l'environnement cloud, et `PIXAGENCY_TOKEN` fourni comme variable d'environnement de cet environnement. Les conversations cloud ouvertes dans un projet claude.ai ne chargent pas les hooks du dépôt et ne sont donc pas suivies (détails dans `docs/hooks.md`).
- `PUT /api/sessions/{id}` reste disponible pour les autres clients (scripts, tests).
- Si Claude Code renomme ou ajoute des événements, seule la table de traduction change.
