# Registre des design patterns

Chaque pattern utilisé dans le code est listé ici avec son emplacement et la raison de son choix. Tout ajout de pattern met ce registre à jour dans le même commit.

## Serveur (Rust)

| Pattern | Emplacement | Justification |
|---|---|---|
| Architecture hexagonale (Ports & Adapters) | découpage des crates | Le domaine ne dépend d'aucune technologie ; les adaptateurs sont interchangeables. |
| Port d'entrée | `SessionUseCases` (`crates/application/src/use_cases.rs`) | Le web dépend d'un trait, pas de `SessionService` : on peut le tester avec un faux et changer l'implémentation. |
| Repository | `SessionRepository` (`crates/domain/src/repository.rs`), `InMemorySessionRepository` (`crates/infrastructure/src/in_memory_repository.rs`) | L'application manipule des sessions sans connaître le stockage ; une base persistante pourra remplacer la mémoire sans autre changement. |
| Strategy | `Clock` (`crates/domain/src/clock.rs`) ; `SystemClock` en est la stratégie concrète de production | Horloge système en production, horloge figée en test : la logique datée devient déterministe. |
| Adapter | `InMemorySessionRepository` et `SystemClock` (adaptateurs des ports du domaine) ; `ApiError` (`crates/web/src/error.rs`) | Traduit une technologie vers un port du domaine, ou une erreur applicative / un corps invalide vers une réponse HTTP. |
| Newtype | `SessionId`, `SessionName` (`crates/domain/src/session.rs`) ; `AccessToken` (`crates/web/src/auth.rs`) | Une valeur validée ne peut pas être confondue avec une simple chaîne ni être construite invalide ; le jeton n'est jamais affiché et se compare en temps constant (crate `subtle`). |
| Anti-Corruption Layer | `crates/application/src/hook_translation.rs` | Le vocabulaire de Claude Code (noms d'événements, types de notification, `cwd`) est traduit en statuts du domaine à un seul endroit ; le domaine ne le voit jamais. |
| Middleware (Chain of Responsibility) | `auth::require_token` (`crates/web/src/auth.rs`), `route_layer` dans `router()` | Le contrôle du jeton entoure les routes d'écriture sans que leurs handlers en aient connaissance. |
| State (simplifié) | `SessionStatus::can_transition_to`, `Session::change_status` | Les transitions autorisées sont définies à un seul endroit. |
| Facade | `SessionService` (`crates/application/src/session_service.rs`) | Point d'entrée unique des cas d'usage pour la couche web. |
| Observer | `SessionUseCases::subscribe` (`tokio::sync::broadcast`), `crates/web/src/events.rs` | Chaque connexion SSE s'abonne aux changements de sessions sans que le service connaisse ses abonnés. |
| Dependency Injection | `SessionService::new`, `AppState` (`crates/web/src/lib.rs`) | Les dépendances sont des traits passés à la construction ; tests et production branchent des implémentations différentes. |
| Composition Root | `crates/server/src/main.rs` | Seul endroit qui connaît tous les types concrets et assemble l'application. |
| Strategy | `banner::Style` (`crates/server/src/banner.rs`) | La même bannière est rendue en couleurs ANSI (terminal) ou en texte brut (logs, `NO_COLOR`), le choix étant fait une seule fois au démarrage. |
| Cancellation Token (annulation coopérative) | `CancellationToken` (`main.rs`, `events.rs`) | Un seul jeton arrête le serveur et ferme les flux SSE ouverts. |

## Interface (JavaScript)

| Pattern | Emplacement | Justification |
|---|---|---|
| Adapter | `crates/web/assets/js/api.js` | Seul module qui connaît les URL et le transport ; l'interface reste indépendante du serveur. |
| Observer | `SessionStore` (`crates/web/assets/js/store.js`) ; observateurs `OfficeView.update`, `renderSessions`, `renderCounters` | Le bureau, la liste et les compteurs s'abonnent au même store et se redessinent à chaque changement ; données et rendu restent découplés. |
| Template | `<template id="session-template">` (`index.html`), `view.js` | Une carte de session est clonée depuis un modèle HTML et remplie par `textContent` : pas d'injection possible. |
| Composition Root | `crates/web/assets/js/main.js` | Assemble l'API, le store et les vues ; seul module qui les connaît tous. |
| Flyweight | `sprite()` et son cache (`crates/web/assets/js/sprites.js`) | Chaque sprite (bureau, écran, bulle, personnage par apparence et pose) est dessiné une seule fois puis partagé par tous les bureaux. |
| Strategy (sélectionnée par statut) | `STATUS_RENDERERS` (`crates/web/assets/js/office.js`) | Un objet de rendu par statut (personnage, écran, bulle) : ajouter un statut revient à ajouter une entrée, sans `if` dispersés. |
| Game Loop | `OfficeView.tick` (`office.js`) | Boucle `requestAnimationFrame` qui ne redessine que si l'image d'animation, les données ou la taille changent, et ne dessine rien quand le bureau n'est pas visible (vue liste, onglet en arrière-plan, où le navigateur ralentit aussi la boucle). |
| Event Delegation | écouteurs de `#desk-labels` (`office.js`) | Un seul jeu d'écouteurs pour toutes les étiquettes ; les boutons sont réutilisés par identifiant de session, ce qui préserve le focus clavier lors des mises à jour en direct. |
