# ADR-007 — Mode portable

- **Statut :** acceptée (26/09/2026, PRD §7.4)

## Décision

L'exe stocke ses données dans `./graphite-data/` à côté de lui si ce dossier existe ou si l'exe est lancé depuis une clé. Sinon, dans `%LOCALAPPDATA%\Graphite\`. Le chemin est affiché dans Paramètres.

## Conséquences

Implémenté par `gr-store::resolve_data_dir` (M2-1). L'affichage du chemin dans Paramètres fait partie de la section « Maintenance » de M8-1, pas encore livrée.
