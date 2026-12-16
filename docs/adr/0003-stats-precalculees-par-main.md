# ADR-003 — Stats précalculées par main (style PT4)

- **Statut :** acceptée (26/09/2026, PRD §7.4)
- **Contexte :** recalculer les stats en rejouant les actions à chaque affichage serait trop lent.

## Décision

À l'import, chaque ligne `hand_players` reçoit des colonnes « opportunité / action » pour chaque stat (PRD §10). Les agrégats deviennent de simples `SUM()/SUM()`, sans rejouer les actions. La même logique alimentera les compteurs incrémentaux du futur HUD (`player_stat_counters`).

## Conséquences

- Toute correction d'une définition de stat impose de recalculer les colonnes des mains déjà importées : rattrapage de M4-3/M4-4 (30/09) et recalcul unique de M4-8 (16/12, ligne `collected` comptée à tort comme décision préflop).
- `player_stat_counters` (M4-6) est différé en V2.
