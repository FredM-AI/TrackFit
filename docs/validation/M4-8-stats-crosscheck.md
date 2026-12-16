# M4-8 — Validation croisée des stats Hero (16/12/2026)

## Méthode

Frédéric n'ayant pas d'autre tracker sous la main, la validation a été faite par un **contrôle indépendant** (décision du 16/12) :

- `tools/crosscheck_stats.py` relit directement les fichiers d'historique Winamax bruts, avec son propre parseur (Python, bibliothèque standard uniquement) et sa propre implémentation des définitions du PRD §10.2. Il ne réutilise ni le code Rust ni la logique des colonnes de stats.
- Pour chaque main présente à la fois dans les fichiers et dans la base, il compare **main par main** le couple (opportunité, action) du Hero avec les colonnes que Graphite a stockées dans `hand_players`.
- Échantillon : les mains réelles de Frédéric, soit 79 691 mains Hero comparées (83 170 mains lues dans les fichiers ; les autres ne sont pas en base, notamment les mains Omaha/Expresso que Graphite n'importe pas).

```
python tools/crosscheck_stats.py --db <graphite.db> --history <dossier history> [--history ...] [--examples N]
```

Le script n'affiche que des agrégats ; `--examples N` ajoute des identifiants de mains (jamais leur contenu) pour diagnostiquer localement.

## Bug trouvé et corrigé

Premier passage : écart maximal de **4,47 points** (FSTEAL), avec 2 913 mains en désaccord sur VPIP/PFR/RFI.

Cause : `gr-stats::preflop` comptait la ligne `X collected N from pot` comme une décision préflop. Le parser la range dans la rue où la main s'arrête, donc en préflop quand tout le monde se couche. Effets :

- **Walk** : la BB « avait la parole », d'où des opportunités VPIP/PFR/RFI en trop (walks exclus par le PRD).
- **Open non suivi** : le `collected` de l'ouvreur était vu comme une décision face à une relance (la sienne), d'où une fausse opportunité de 3-bet, et de défense face à son propre steal en SB.

Correctif : seules les décisions fold/check/call/raise sont retenues en préflop (le postflop le faisait déjà). Deux tests reproduisent les mains réelles. Les mains déjà importées sont recalculées une fois au démarrage (`recompute_seat_stats_after_m4_8`, ~6 min pour 79 691 mains en build debug).

## Résultat après correctif (base recalculée)

| Stat | Graphite | Script | Écart (points) | Mains en désaccord |
|---|---|---|---|---|
| VPIP | 35,21 % (27 027 / 76 751) | 35,21 % (27 027 / 76 751) | 0,00 | 0 |
| PFR | 21,02 % (16 136 / 76 751) | 21,02 % (16 136 / 76 751) | 0,00 | 0 |
| RFI | 30,87 % (11 813 / 38 262) | 30,87 % (11 813 / 38 262) | 0,00 | 0 |
| 3B | 8,16 % (2 153 / 26 396) | 8,16 % (2 153 / 26 396) | 0,00 | 0 |
| F3B | 48,46 % (1 104 / 2 278) | 48,46 % (1 104 / 2 278) | 0,00 | 0 |
| ATS | 35,66 % (8 638 / 24 225) | 35,58 % (8 705 / 24 467) | 0,08 | 242 |
| FSTEAL | 60,95 % (5 902 / 9 684) | 61,01 % (5 952 / 9 755) | 0,07 | 71 |
| RSTEAL | 10,71 % (1 037 / 9 684) | 10,69 % (1 043 / 9 755) | 0,02 | 71 |
| CBF | 56,65 % (3 506 / 6 189) | 56,65 % (3 506 / 6 189) | 0,00 | 0 |
| FCBF | 45,26 % (1 480 / 3 270) | 45,26 % (1 480 / 3 270) | 0,00 | 0 |
| WTSD | 38,74 % (9 472 / 24 448) | 38,74 % (9 472 / 24 448) | 0,00 | 0 |
| W$SD | 60,97 % (5 775 / 9 472) | 60,97 % (5 775 / 9 472) | 0,00 | 0 |

**Écart maximal : 0,08 point. Critère d'acceptation (< 0,5 point) atteint.**

## Différences de définition documentées

1. **Position « CO » à 4 joueurs servis** : tous les désaccords restants (ATS, FSTEAL, RSTEAL) sont sur des mains à 4 joueurs. Graphite nomme les sièges BTN, SB, BB, **UTG** ; le script (comme PokerTracker/HM3) nomme le siège avant le bouton **CO**. Graphite ne compte donc pas de tentative de steal depuis ce siège. Impact global : < 0,1 point. Proposition dans « Idées / à trier » du backlog (changement de nommage à valider par Frédéric, car il touche les rapports par position).
2. **Fold to c-bet** : l'opportunité exige que la dernière action agressive avant la décision soit le c-bet lui-même (une relance entre les deux l'annule), convention des trackers. Le premier passage du script était plus large ; il a été aligné sur Graphite.
3. **Blinde morte** : sur une main sans small blind postée, Graphite comme le script dérivent les positions de l'ordre des sièges à partir du bouton ; le joueur qui poste la grosse blinde peut alors être étiqueté SB. Pas de désaccord entre les deux (même règle), mais l'étiquette est discutable. Noté dans « Idées / à trier ».

## Non couvert

LIMP, OSHOVE, 4B, CBT, WWSF, AF et AFQ ne sont pas comparés. Les définitions couvertes ci-dessus partagent la même reconstruction des décisions ; les stats non couvertes reposent sur les mêmes mécanismes.
