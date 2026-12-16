# ADR-001 — SQLite source de vérité

- **Statut :** acceptée (26/09/2026, PRD §7.4) ; écart d'implémentation constaté le 16/12/2026
- **Contexte :** Graphite doit stocker des centaines de milliers de mains sur une machine modeste, sans serveur, avec des écritures continues (temps réel) et des lectures concurrentes (écrans).

## Décision

Toutes les écritures passent par SQLite en mode WAL. Un seul writer (tâche dédiée), plusieurs lecteurs.

## Conséquences

- Les lectures passent par un pool (`r2d2`) et ne bloquent pas les écritures (WAL).
- DuckDB n'est qu'une couche dérivée, reconstructible (ADR-002).

## Écart constaté (16/12/2026, M8-0)

Le « writer unique » est implémenté comme un `Mutex<Connection>` partagé (`gr-store::Store::writer`), pas comme une tâche dédiée. Conséquence observée : un rattrapage tenant ce mutex pendant de longues minutes a figé la fenêtre, une commande Tauri synchrone attendant le même mutex sur le thread de l'interface.

Correctifs de M8-0 : toutes les commandes Tauri s'exécutent hors du thread de la fenêtre ; les rattrapages calculent hors du mutex et n'écrivent que par lots courts. Le mutex partagé est conservé ; passer à une tâche d'écriture dédiée (canal de commandes) reste possible si un nouveau blocage apparaît.
