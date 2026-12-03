# Brancher Claude Code sur Pixagency

Claude Code signale lui-même l'état de chaque session grâce à ses **hooks HTTP** : à chaque étape (démarrage, prompt, demande de permission, fin de tour…), il envoie le JSON de l'événement à `POST /api/hooks`. Décision et table de traduction : [ADR 0005](adr/0005-source-des-sessions-hooks-claude-code.md).

## 1. Protéger le serveur

Choisir un jeton aléatoire et le donner au serveur :

```bash
openssl rand -hex 32   # à copier dans PIXAGENCY_TOKEN
```

`docker-compose.yml` transmet déjà `PIXAGENCY_TOKEN` au conteneur. Mettre la valeur dans un fichier `.env` à côté du compose (ignoré par git) :

```bash
echo "PIXAGENCY_TOKEN=<jeton>" > .env
docker compose up -d --build
```

Sans jeton, le serveur accepte toutes les écritures et l'indique dans ses logs au démarrage.

## 2. Configurer Claude Code

Sur chaque machine qui lance Claude Code :

1. Exporter le même jeton dans l'environnement du shell (par exemple dans `~/.bashrc` ou `~/.zshrc`) :

   ```bash
   export PIXAGENCY_TOKEN=<jeton>
   ```

2. Copier le bloc `hooks` de [`hooks/claude-settings.example.json`](../hooks/claude-settings.example.json) dans `~/.claude/settings.json` (fusionner avec un bloc `hooks` existant si besoin).
3. Remplacer `http://localhost:8080` par l'adresse du serveur Pixagency, dans chaque `url`.

Les hooks de tous les niveaux de configuration se cumulent : ce bloc s'ajoute aux hooks déjà définis dans les projets.

### Pourquoi ces réglages

- `"timeout": 3` : Claude Code attend la réponse du hook avant de continuer ; par défaut il patienterait jusqu'à 600 s si le serveur ne répondait pas. Contrepartie : si le serveur est injoignable sans refuser la connexion (machine éteinte derrière un pare-feu, par exemple), chaque événement écouté peut ralentir Claude jusqu'à 3 s. Retirer le bloc `hooks` quand le serveur est arrêté pour longtemps.
- `allowedEnvVars` : Claude Code ne remplace `$PIXAGENCY_TOKEN` dans les en-têtes que pour les variables listées ici.
- Un échec du hook (serveur arrêté, mauvais jeton) n'est pas bloquant : Claude continue, la session n'apparaît simplement pas à jour.

## 3. Vérifier

1. Ouvrir l'interface (`http://<serveur>:8080`).
2. Lancer `claude` dans un projet : une carte `<dossier> · <8 premiers caractères de l'id>` apparaît en « Démarrage ».
3. Envoyer un prompt : elle passe « En cours », puis « En attente » quand Claude a fini ou demande une permission.

Test manuel sans Claude Code :

```bash
curl -i -X POST http://localhost:8080/api/hooks \
  -H "Authorization: Bearer $PIXAGENCY_TOKEN" \
  -H 'content-type: application/json' \
  -d '{"session_id":"demo-0001","cwd":"/home/moi/projet","hook_event_name":"SessionStart"}'
# HTTP/1.1 204 No Content
```

## Sessions lancées depuis le téléphone (cloud)

Une session lancée depuis l'application mobile ou claude.ai/code s'exécute dans le cloud, et ses hooks aussi. Trois différences avec une machine locale :

1. **`~/.claude/settings.json` n'est pas lu** : une session cloud part d'un clone du dépôt et n'applique que les hooks du `.claude/settings.json` **du dépôt** (session avec un seul dépôt). Pour suivre un projet depuis le cloud, commiter le bloc `hooks` dans `.claude/settings.json` de ce dépôt.
2. **Le serveur doit être joignable depuis Internet**, en HTTPS (par exemple derrière Caddy), et son domaine autorisé dans l'environnement cloud : *Network access* → **Limited**, puis ajouter le domaine dans **Allowed domains**. Utiliser cette adresse publique dans `url`.
3. **Le jeton** : ajouter `PIXAGENCY_TOKEN` dans les **Environment variables** de l'environnement cloud. Ces variables sont lisibles par toute personne qui utilise l'environnement : réserver ce réglage à un environnement personnel.

Limites :

- Une conversation cloud ouverte **dans un projet claude.ai** ne charge pas les hooks du dépôt : ses sessions n'apparaîtront pas dans Pixagency.
- Sur une machine locale qui a aussi le bloc dans `~/.claude/settings.json`, les hooks du dépôt et ceux de l'utilisateur se cumulent : chaque événement est envoyé deux fois. C'est sans effet sur l'affichage (un signalement identique est ignoré), mais cela double l'attente ; retirer alors le bloc utilisateur ou celui du dépôt.

## Dépannage

| Symptôme | Cause probable |
|---|---|
| Aucune carte n'apparaît | `url` injoignable depuis la machine, ou bloc `hooks` mal fusionné dans `settings.json`. |
| `401` dans les logs Claude Code | `PIXAGENCY_TOKEN` absent du shell, différent de celui du serveur, ou absent de `allowedEnvVars`. |
| Statut figé sur « En cours » | L'événement `Stop` n'est pas configuré. |
| `hook rejected` dans les logs du serveur | Transition refusée (par exemple `completed` → `failed`) ; sans conséquence pour Claude. |
