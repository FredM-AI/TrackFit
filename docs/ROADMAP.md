# ROADMAP — Graphite après la v1.0

Version du 17/12/2026, validée par Frédéric. Le détail des stories arrive dans `docs/BACKLOG.md` au démarrage de chaque version. Le contexte des sujets différés est dans `docs/V2.md`.

Trois thèmes : **[E]** amélioration de l'existant (fonctions, écran par écran), **[U]** UX/UI, **[N]** nouvelles fonctionnalités. Les références `A-n` renvoient à l'audit du 17/12 (en fin de fichier).

## Décisions du 17/12

- **v1.2 = Leaks et benchmarks** (M7-2), seule nouvelle fonctionnalité prioritaire.
- **Autres rooms (iPoker, 888) : idée V3+**, retirées de la V1.1 du PRD.
- **Position « CO » à 4 joueurs : alignement sur PokerTracker/HM3** (le siège avant le bouton devient CO).
- Un audit UX/UI des 8 écrans sur les données réelles (79 694 mains) a été fait avant de figer la v1.1.

## v1.1 — Fiabilité, cohérence et filtres

Objectif : que tout ce qui existe soit juste, cohérent d'un écran à l'autre, et filtrable.

**Découpée le 17/12 en jalon M9** (`docs/BACKLOG.md`, 18 stories, une seule release à la fin). La revue a ajouté le correctif parser **M9-0** (~1 150 mains Hold'em rejetées), la fenêtre mémorisée (**M9-15**) et l'écran Glossaire (M9-7). Le tableau ci-dessous est la version de départ ; le backlog fait foi.

| # | Thème | Contenu | Audit |
|---|---|---|---|
| 1 | E | Formatage : plus de signe « + » sur les valeurs non signées (buy-in, coût, frais, ABI, profondeur, pourcentages de stats, équité) | A-1 |
| 2 | E/U | Filtre de période **partagé par tous les écrans** (aujourd'hui chaque écran a le sien) et présent sur Rapports | A-2 |
| 3 | E | Tri : ordre chronologique correct dans Tournois, plus récent en premier, en-têtes triables (Tournois, Mains, pivot de Résultats) | A-3 |
| 4 | E | Rapports : positions dans l'ordre de la table (EP, MP, LP, Blinds), tranches de profondeur dans l'ordre numérique | A-4 |
| 5 | E | Omaha et Expresso ignorés à l'import (fin des 12 120 « erreurs ») ; écran Logs : chargement visible, liste virtualisée, regroupement par fichier et par code, « tout ignorer » | A-5 |
| 6 | E | Mains de Hero sans position (« — », ~1 400 mains) : comprendre et corriger | A-6 |
| 7 | E | CO à 4 joueurs (décidé), puis blinde morte et bouton mort | M4-8 |
| 8 | E | Messages d'erreur du backend traduits (codes d'erreur côté UI) | M8-3 |
| 9 | U | Double barre de défilement horizontale (Tournois, Mains) | 30/09 |
| 10 | U | Échantillons faibles signalés aussi sur les KPIs (ROI -100 % sur 1 tournoi) ; libellés G1…G6 retirés des titres ; infobulles sur les acronymes (OSHOVE, F3B, ATS…) | A-7, A-8 |
| 11 | U/E | **Refonte du panneau de filtres** (liste déroulante de périodes, période libre nommée, préset sans champ permanent, barre qui ne déborde plus en fenêtre étroite) + les 12 dimensions restantes du §11 hors Phase et Tags | A-9, M8-11 |
| 12 | E | Paramètres reportés : mode de profondeur et tranches de tapis (ADR-003), tranches de buy-in, unité bb/jetons, dossier de sauvegarde, workers d'import | M8-1 |
| 13 | E | Campagne de performance M8-4 (avec `gr-synth` multi-rues) | M8-4 |
| 14 | E | Technique : `clippy::unwrap_used`/`expect_used` en `deny`, `gr-store` via le trait `RoomParser`, tests UI de routage et d'import | revue 16/12 |

## v1.2 — Analyse : leaks et lisibilité des mains

Objectif : trouver ses leaks et remonter jusqu'à la main. Les leaks renvoient vers la liste des mains puis le Replayer : ces deux écrans sont améliorés dans la même version.

| # | Thème | Contenu | Audit |
|---|---|---|---|
| 1 | N | **Leaks et benchmarks** (M7-2, PRD §12) : benchmarks par défaut, matrice stat × profondeur, top 10 pondéré, clic → mains filtrées → Replayer, import/export JSON | — |
| 2 | U | Mains : tableau sur toute la largeur, cartes et board avec symboles de couleur et espacés, recherche | A-10 |
| 3 | U | Replayer : mises devant les sièges, positions affichées, gagnant et montant gagné en fin de main (aujourd'hui « Pot : 0 »), table plus grande, vraies images de cartes | A-11 |
| 4 | U | Détail d'un tournoi : all-in cliquables vers le Replayer, liste des mains du tournoi | A-12 |
| 5 | U | Grille 13×13 utile : VPIP/PFR ou résultat en bb par main (pas seulement le nombre de mains distribuées), légende, taille adaptée à l'écran | A-13 |
| 6 | U | Rapport open-shove en matrice profondeur × position plutôt qu'en longue liste | A-14 |
| 7 | U | Gabarit des pages : largeur cohérente (Logs et Paramètres en colonne étroite, Accueil et Rapports à moitié vides), navigation par sections dans Paramètres, total et tri dans le pivot | A-15 |

## Ensuite (non priorisé, à arbitrer après la v1.2)

- [N] Tags libres et notes par main (M7-4), filtre par tag.
- [N] Phases du tournoi (M4-5), filtre Phase.
- [N] Constructeur de rapports générique (M7-1 phase 2).
- [N] Simulateur de downswing (G7).
- [E] Édition des métadonnées d'un tournoi : ticket, vitesse (décision du 30/09 : V2).
- [E] Spike `gr-winmon` (M8-5), préalable au HUD.

## V2

- Classification des adversaires (M7-5), fiche joueur et recherche.
- Compteurs incrémentaux (M4-6).
- DuckDB étendu à Résultats et Accueil.
- HUD overlay, popups, notes, tiling. **Prérequis : confirmation écrite de Winamax (R-COMP-2).**

## V3+ (idées)

- Parsers iPoker et 888 (tournois en €).
- ICM et push/fold post-session, export de mains, diagnostic IA.

---

## Audit UX/UI du 17/12/2026

Fait sur `main` (v1.0.0) via `just dev`, fenêtre maximisée, base réelle de Frédéric (79 694 mains, 818 tournois).

- **A-1 · Signes « + » partout.** Buy-in `+5,00 €` (Tournois), coût/frais/ABI `+9,25 €` (pivot), axe G3 `+2,00 € → +5,00 €`, ABI `+0,25 €` et frais `+0,03 €` (Accueil), profondeur `+16,4 bb` (Mains), stats `+32,8 %` (Rapports), équité `+56,8 %` (Replayer). Le format signé est appliqué à des valeurs qui ne sont pas des écarts.
- **A-2 · Filtre de période propre à chaque écran.** Au même moment : Accueil sur « Tout », Résultats sans période, Tournois du 08/11 au 15/12, Mains sur « Ce mois ». Rapports n'a pas de barre de filtres. La courbe de profit de l'Accueil reste sur tout l'historique quand « Aujourd'hui » est choisi (à clarifier : voulu ou non).
- **A-3 · Tri de Tournois.** Ordre croissant, et à l'intérieur d'un jour les heures sont dans le désordre (20:04, 20:06, 15:15, 16:15). Un clic sur un en-tête ne trie pas.
- **A-4 · Ordre dans Rapports.** Positions par ordre alphabétique (—, Blinds, EP, LP, MP). Profondeurs triées comme du texte : `10-15`, `100+`, `15-25`… `<10` en dernier.
- **A-5 · Écran Logs.** 12 120 erreurs ouvertes, toutes Omaha (`UNKNOWN_LINE`). La liste met ~25 s à apparaître sans indicateur (on croit qu'elle est vide), n'est pas virtualisée, et ne permet ni regroupement ni action groupée.
- **A-6 · Position manquante.** Des mains de Hero sans position (« — » dans Mains, ligne « — » de 1 421 mains dans Rapports).
- **A-7 · Petits échantillons.** Le seuil d'échantillon grise les stats, pas les KPIs : ROI -100 % et ITM 0 % affichés sans nuance sur 1 tournoi.
- **A-8 · Libellés techniques.** Titres « Courbe de profit (G1) »… (G4 absent, donc numérotation trouée) ; acronymes sans explication dans Rapports.
- **A-9 · Barre de filtres.** Champ « Nom du preset » et bouton « Enregistrer » toujours affichés ; en fenêtre non maximisée, la barre déborde (barre de défilement, libellés sur deux lignes).
- **A-10 · Mains.** Le tableau n'occupe que ~55 % de la largeur ; cartes et board en texte collé (`5s5cAsAd5d`), difficiles à lire ; colonne Tags toujours vide.
- **A-11 · Replayer.** Table petite au milieu d'une page vide ; pas de mises visibles ni de positions sur les sièges ; en fin de main « Pot : 0 » sans gagnant ni montant ; pas de retour à la liste.
- **A-12 · Détail d'un tournoi.** Les all-in et les adversaires ne sont pas cliquables ; pas d'accès aux mains du tournoi.
- **A-13 · Grille 13×13.** Elle montre seulement combien de fois chaque main a été distribuée (les offsuit ressortent car plus fréquentes), sans légende ; cases très grandes qui dépassent de l'écran, texte peu contrasté sur les cases claires.
- **A-14 · Rapport open-shove.** 40 lignes profondeur × position en liste ; une matrice serait lisible d'un coup d'œil.
- **A-15 · Gabarit.** Logs et Paramètres en colonne étroite centrée, Accueil et Rapports avec une moitié d'écran vide ; Paramètres est une longue colonne sans navigation ; pivot sans ligne de total.
