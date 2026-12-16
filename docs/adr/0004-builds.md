# ADR-004 — Builds

- **Statut :** acceptée (26/09/2026, PRD §7.4)
- **Contexte :** la machine de développement (Celeron N5095A) compile lentement.

## Décision

Les builds de release se font sur GitHub Actions (`windows-latest`). En local, le profil `dev` utilise `opt-level=1` pour les dépendances et une compilation incrémentale. DuckDB peut être désactivé en dev (`--no-default-features`) pour accélérer la compilation.

## Conséquences

- `gr-equity` est compilé en `opt-level=2` même en dev (calcul d'équité trop lent sinon).
- M8-0 (16/12) : `gr-parser-winamax`, `gr-stats` et `gr-store` passent en `opt-level=1` en dev (le rattrapage de démarrage durait plus de 12 minutes à `opt-level=0`).
