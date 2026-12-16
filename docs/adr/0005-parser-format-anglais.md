# ADR-005 — Parser au format anglais, libellés externalisés

- **Statut :** acceptée, révisée le 26/09/2026 après analyse du corpus (PRD §7.4) ; écart constaté le 16/12/2026
- **Contexte :** les fichiers Winamax sont en anglais même avec un client en français.

## Décision

Le parser est une machine à états, et ses libellés sont regroupés dans un seul dictionnaire `en.toml`. Si une variante est un jour observée, il suffira d'ajouter un dictionnaire, sans toucher à la logique. Aucun dictionnaire FR n'est construit par anticipation.

## Écart constaté (16/12/2026, revue M8-11)

Il n'existe pas de fichier `en.toml` : les libellés sont des chaînes littérales dans `crates/gr-parser-winamax/src/hand.rs`. Sans conséquence tant qu'une seule langue de fichier existe (aucune variante observée) ; à externaliser si une variante apparaît. CLAUDE.md §5 mentionne encore `en.toml`.
