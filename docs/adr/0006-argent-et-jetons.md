# ADR-006 — Argent et jetons

- **Statut :** acceptée (26/09/2026, PRD §7.4)

## Décision

Montants en € stockés en **centimes (`i64`)**. Jetons en **`i64`**. Montants en bb calculés à la volée (`f64`) ; jamais de flottant stocké pour l'argent. Horodatages en **UTC** (`i64` epoch ms), affichés en Europe/Paris par défaut.

## Conséquences

Règle R-MONEY de CLAUDE.md. Les ratios (ROI, ITM…) sont des `f64` dérivés pour l'affichage, jamais stockés.
