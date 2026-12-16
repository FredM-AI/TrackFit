# ADR-002 — DuckDB comme couche analytique dérivée

- **Statut :** acceptée (26/09/2026, PRD §7.4) ; activée en release le 16/12/2026 (M8-8)
- **Contexte :** les rapports agrégés sur des millions de mains sont lents en SQLite sur la machine cible.

## Décision

- DuckDB est alimenté par **synchronisation incrémentale** depuis SQLite (curseur `hands.id`) après chaque lot d'import. Pas d'extension `sqlite_scanner` : elle se télécharge à l'exécution et Graphite n'accède pas au réseau.
- Le fichier `analytics.duckdb` est **reconstructible** à tout moment (bouton « Reconstruire l'index analytique ») et n'est pas sauvegardé.
- Les requêtes de rapports passent par le trait `AnalyticsBackend` ; l'implémentation SQLite reste la référence.
- **Porte de décision :** DuckDB n'est activé par défaut que s'il divise par 3 ou plus le temps des rapports sur 2 M mains synthétiques.

## Conséquences

- M7-6 (30/09) : ×44,3 mesuré sur 2 M mains (SQLite 5,39 s, DuckDB 122 ms) ; porte franchie.
- M8-8 (16/12) : la release est construite avec la feature `analytics-duckdb` ; la CI compile et teste la feature. `just dev` reste sans DuckDB.
- R-NET : la build embarquée de DuckDB active par défaut le téléchargement et le chargement automatiques d'extensions ; les deux sont coupés à l'ouverture (M8-8).
