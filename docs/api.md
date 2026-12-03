# API HTTP

Base : `http://<hôte>:8080`. Toutes les réponses JSON utilisent `snake_case`.

## Authentification

Si la variable d'environnement `PIXAGENCY_TOKEN` est définie, les routes d'écriture (`PUT /api/sessions/{id}`, `POST /api/hooks`) exigent l'en-tête `Authorization: Bearer <jeton>` (schéma insensible à la casse) ; sinon elles répondent `401` avec `{"error": ...}`. Les routes de lecture restent ouvertes.

## Objet `Session`

```json
{
  "id": "demo-1",
  "name": "Refacto Cyward",
  "status": "running",
  "updated_at": "2026-12-03T17:31:17.509290602Z"
}
```

| Champ | Type | Règle |
|---|---|---|
| `id` | chaîne | 1 à 128 caractères parmi `A-Z a-z 0-9 - _ .` |
| `name` | chaîne | 1 à 200 caractères après suppression des espaces autour |
| `status` | chaîne | `starting`, `running`, `waiting`, `completed`, `failed` |
| `updated_at` | date RFC 3339 (UTC) | instant du dernier changement de statut ou de nom (un signalement identique ne le modifie pas) |

## Endpoints

### `GET /api/health`

Sonde de vie. Réponse `200` : `{"status":"ok"}`.

### `GET /api/sessions`

Liste de toutes les sessions, triées par `id`. Réponse `200` : tableau de `Session`.

### `PUT /api/sessions/{id}`

Crée la session ou met à jour son nom et son statut. Renvoyer la même requête est sans effet de bord (idempotent), y compris pour une session terminée. Une session terminée peut reprendre avec n'importe quel statut actif.

Corps :

```json
{ "name": "Refacto Cyward", "status": "waiting" }
```

| Code | Cas |
|---|---|
| `200` | Session créée ou mise à jour ; le corps contient la `Session`. |
| `400` | Corps qui n'est pas du JSON valide. |
| `401` | Jeton absent ou invalide (si `PIXAGENCY_TOKEN` est défini). |
| `409` | Transition interdite : passage direct entre `completed` et `failed`. |
| `415` | En-tête `Content-Type: application/json` absent. |
| `422` | Identifiant ou nom invalide, statut inconnu ou champ manquant. |
| `500` | Échec du stockage. |

Toutes les erreurs renvoient `{"error": "<message>"}` ; la valeur rejetée y est tronquée à 64 caractères.

Exemple :

```bash
curl -X PUT http://localhost:8080/api/sessions/demo-1 \
  -H 'content-type: application/json' \
  -d '{"name":"Refacto Cyward","status":"running"}'
```

### `POST /api/hooks`

Reçoit le JSON d'un hook HTTP de Claude Code (16 Mio maximum), tel quel (voir [ADR 0005](adr/0005-source-des-sessions-hooks-claude-code.md) et [docs/hooks.md](hooks.md)). Champs lus : `session_id`, `hook_event_name`, `cwd` (facultatif), `notification_type` (facultatif) ; les autres sont ignorés.

| Code | Cas |
|---|---|
| `204` | Événement lisible : appliqué, ignoré (sans effet sur le statut) ou refusé par une règle métier (journalisé). Corps vide, ce que Claude Code traite comme un succès. |
| `400` / `415` / `422` | Corps illisible ou champ obligatoire absent (`{"error": ...}`). |
| `413` | Corps de plus de 16 Mio. |
| `401` | Jeton absent ou invalide (si `PIXAGENCY_TOKEN` est défini). |
| `500` | Échec du stockage. |

### `GET /api/events`

Flux Server-Sent Events (voir [ADR 0002](adr/0002-temps-reel-sse.md)).

| Événement | Données | Action attendue du client |
|---|---|---|
| `session` | `{"type":"upserted","session":<Session>}` | mettre à jour la session |
| `resync` | vide | recharger `GET /api/sessions` (des événements ont été perdus) |

Le flux commence toujours par un `resync` : le client recharge alors la liste, sans risque de manquer un changement survenu avant son abonnement.

Un commentaire keep-alive est envoyé régulièrement. Le flux se ferme à l'arrêt du serveur. `EventSource` se reconnecte seul après une coupure réseau, mais abandonne après une réponse HTTP en erreur (par exemple un `502` du reverse proxy pendant un redémarrage) : le client doit alors recréer la connexion, ce que fait `api.js` avec un délai exponentiel (1 s à 30 s).

### Autres chemins

Fichiers de l'interface en `GET`/`HEAD` (`/` → `index.html`, `/style.css`, `/js/*.js`), avec `Content-Security-Policy` et `Cache-Control: no-cache`. Chemin inconnu : `404` ; autre méthode : `405`.
