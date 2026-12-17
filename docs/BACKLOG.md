# BACKLOG — Graphite V1

Statuts : `TODO` · `DOING` · `DONE` · `BLOCKED(raison)`
Priorités (MoSCoW) : **M** = Must, **S** = Should, **C** = Could (glisse en V1.1 si retard)
Références : `§x` = section de `docs/PRD.md`.

## Planning (V1 le 31/12/2026)

| Jalon | Semaines | Dates | Livrable démontrable |
|---|---|---|---|
| M0 Fondations | S1 | 28/09 → 04/10 | Repo, CI verte, app Tauri vide aux couleurs Graphite, corpus reçu et format documenté |
| M1 Parser Winamax | S2–S3 | 05/10 → 18/10 | 100 % du corpus parsé, snapshots validés |
| M2 Stockage + import en masse + logs | S4 | 19/10 → 25/10 | Import d'un dossier complet en base, écran Logs |
| M3 Temps réel + sessions | S5 | 26/10 → 01/11 | Main visible < 2 s pendant le jeu |
| M4 Moteur de stats | S6–S7 | 02/11 → 15/11 | Stats Hero correctes par position, profondeur et phase |
| M5 Résultats MTT + EV all-in | S8 | 16/11 → 22/11 | KPIs au centime, équité validée |
| M6 Écrans principaux | S9–S10 | 23/11 → 06/12 | Accueil, Résultats, Tournois, Mains, filtres |
| M7 Analyse | S11–S12 | 07/12 → 20/12 | Rapports, Leaks, Replayer, tags, classification |
| M8 Finitions + release | S13–S14 | 21/12 → 31/12 | Paramètres, sauvegardes, i18n, perf, **v1.0.0 portable** |

Le calendrier est serré. En cas de retard, les stories **C** glissent d'abord en V1.1, puis les **S**.

## Point d'étape — 17/12/2026

- **v1.0.0 publiée** le 16/12 (zip portable de 15,3 Mo, DuckDB inclus) et validée par Frédéric le 17/12 (M8-6 `DONE`).
- **Roadmap post-v1.0 validée le 17/12 : `docs/ROADMAP.md`.** v1.1 = fiabilité, cohérence et filtres ; v1.2 = leaks et benchmarks + lisibilité des mains ; autres rooms en idée V3+. Elle intègre l'audit UX/UI du 17/12 (constats A-1 à A-15).
- **Décision du 17/12 :** position « CO » à 4 joueurs alignée sur PokerTracker/HM3 (v1.1, item 7).
- M8-4 (campagne de performance) passe en v1.1 ; M8-5 (spike `gr-winmon`) passe dans « Ensuite ».
- **Jalon M9 (v1.1) écrit le 17/12** après revue story par story avec Frédéric : 18 stories, une seule release v1.1 à la fin, tests de Frédéric via `just dev`. **Prochaine story : M9-0** (correctif parser, ~1 150 mains Hold'em rejetées).
- **Hors git :** `images/` (cartes à jouer, prévues pour le Replayer en v1.2), volontairement non versionné.

---

## M0 — Fondations

### M0-1 · Création du repo GitHub · M · `DONE` — repo créé, premier commit poussé, `main` protégée (PR obligatoire, 0 approbation requise, pas de push direct, admins inclus) le 26/09.
**Action de Frédéric (manuelle, ~15 min), guidée par Claude Code :**
1. Créer un compte GitHub (si besoin) et installer **Git for Windows** et **GitHub CLI** : `winget install Git.Git GitHub.cli`.
2. `gh auth login` (HTTPS, via le navigateur).
3. Laisser Claude Code exécuter : `gh repo create graphite --private --clone`.
4. Dans GitHub, Settings > Branches : protéger `main` (PR requise + CI verte).

**Critères d'acceptation :**
- Repo privé `graphite` créé.
- Premier commit contenant `CLAUDE.md`, `docs/PRD.md`, `docs/BACKLOG.md`, `.gitignore` (Rust/Node/Tauri + `graphite-data/`, `*.db`, `fixtures/raw/`).

### M0-2 · Toolchain et squelette du workspace · M · `DONE` — le 26/09.
- Installé : Rust stable MSVC (rustup), VS Build Tools 2022 (C++), Node **22.17** (déjà présent, pas de LTS 20 réinstallé — à surveiller si un module natif l'exige), pnpm, `just`. `sccache` non installé (optionnel).
- Workspace Cargo créé (10 crates vides de la §7.3, lint `clippy::pedantic` en warn), `src-tauri` (Tauri 2 via `cargo tauri init`) et `ui` (Vite + React 19 + TS strict + Tailwind v4 + TanStack Query/Table + Zustand + i18next + ECharts + Vitest/Testing Library). **shadcn/ui non initialisé** : ses presets de police (Geist/Lucide) entrent en conflit avec les polices Inter/JetBrains Mono du PRD §16 — à faire dans M0-5 avec les tokens de design.
- `justfile` créé avec les commandes de `CLAUDE.md` §4 (`just perf` dépend de `tools/perf.ps1`, pas encore créé — prévu en M8-4).
- Bug résolu : conflit de versions `windows-core` (0.61.2 vs 0.62.2) entre `tauri-runtime` 2.12.0 et `tauri-runtime-wry` 2.11.4 — épinglé `tauri-runtime = 2.11.3` dans `Cargo.lock`.

**CA :**
- `just dev` ouvre une fenêtre « Graphite ». ✅ (vérifié, process tué après confirmation)
- `just check` passe. ✅ (fmt, clippy, cargo test, ui lint/typecheck/test)
- Profil `dev` configuré (`[profile.dev.package."*"] opt-level = 1`). ✅

### M0-3 · CI et release GitHub Actions · M · `DONE` — le 27/09.
- CI verte sur `main` (job `linux` ~10-20s, job `windows` ~3min avec cache chaud). Les deux checks sont désormais obligatoires dans la protection de `main`.
- `release.yml` validé de bout en bout sur le tag `v0.0.1` → [release GitHub](https://github.com/FredM-AI/TrackFit/releases/tag/v0.0.1) avec `graphite-v0.0.1-portable.zip`. Trois bugs corrigés en cours de route :
  1. chemin de l'exe faux (`src-tauri/target/...` au lieu de `target/...` : un workspace Cargo partage un seul `target/` à la racine) ;
  2. `--features analytics-duckdb` retiré du build (la feature n'existe pas encore, elle arrive en M7-6) ;
  3. `permissions: contents: write` manquant sur le workflow (le `GITHUB_TOKEN` par défaut est en lecture seule).

**CA :**
- CI verte sur `main`. ✅
- Un tag `v0.0.1` produit `graphite-v0.0.1-portable.zip` qui démarre sur la machine de Frédéric. ✅ (build validé sur CI ; démarrage à confirmer par Frédéric sur sa machine)
- `ci.yml` :
  - job `linux` (ubuntu-latest) : fmt, clippy et tests des crates pures (`gr-core`, `gr-parser-*`, `gr-stats`, `gr-equity`) ;
  - job `windows` (windows-latest) : build Tauri, tests complets et tests `ui` ;
  - cache `Swatinem/rust-cache` + cache pnpm ;
  - déclenchement sur push et PR.
- `release.yml` : sur tag `v*`, `tauri build --no-bundle` avec `--features analytics-duckdb`, zip de l'exe + README, création d'une GitHub Release.

**CA :**
- CI verte sur `main`.
- Un tag `v0.0.1` produit `graphite-v0.0.1-portable.zip` qui démarre sur la machine de Frédéric.

**Note sur le quota :** repo privé = 2 000 min/mois gratuites, et les minutes Windows comptent double. Le job Linux fait l'essentiel des tests. Le job Windows ne tourne que sur les PR et `main`.

### M0-4 · Corpus réel et documentation du format Winamax · M · `DONE` — corpus élargi (620+ tournois réels, pseudo `AFeuDoux`) déposé et anonymisé le 27/09. Liste des inconnues validée par Frédéric le 27/09 (les 3 cas encore manquants sont différés, voir « Idées / à trier »).
**Déjà fait :**
- `docs/formats/winamax.md`, `tools/anonymize.py` (porté en Python, exécuté via un Python installé pour l'occasion — `just` ne le requiert pas, seul Claude Code s'en sert ponctuellement).
- 5 nouveaux fixtures anonymisés à partir du corpus réel déposé dans `fixtures/raw/` (1056 fichiers, 528 tournois, gitignoré) : `classic-itm/` (classique sans KO, ITM), `mystery-ko/` (Mystery KO), `freeroll/` (freeroll MTT 16 580 inscrits), `final-table-heads-up/` (table finale + heads-up réel sur 218 inscrits), `multi-flight-day1/` (multi-flights, `Flight ID` non nul). Plus un edge-case `escaped-currency-in-title/` (nom de tournoi mal ré-encodé).
- 7/7 cas du §7 de `winamax.md` traités : 4 couverts avec fixture (classique, Mystery KO, freeroll, table finale/heads-up), 3 confirmés **toujours non observables** dans ce corpus de 620+ tournois (ticket payé, satellite ticket gagné, fichier copié en cours de tournoi — voir §7 de `winamax.md` pour le détail).
- Bonus hors périmètre initial : multi-flights documentés (`Type: flight`, `Flight ID` réel), formats hors scope D2 identifiés dans le corpus brut (Expresso `Mode: sng`, Omaha `*_real_omaha_pot-limit*`) — à faire détecter/rejeter par le parser plutôt qu'à parser.
- M1-1 à M1-6 peuvent démarrer sans blocage ; seules les parties « payé/gagné via ticket » de M1-6/M5-2 resteront non implémentables tant qu'un exemple n'existe pas.

**Action de Frédéric :** copier dans `fixtures/raw/` (ignoré par git) le contenu de `%APPDATA%\winamax\documents\accounts\<pseudo>\History\`. Le corpus doit contenir au minimum 300 mains et 20 summaries couvrant : classique, PKO, Mystery KO, Space KO, freeroll, satellite avec ticket gagné, tournoi joué via ticket, re-entry, heads-up final, all-in multiway avec side pots.

**Claude Code :**
- écrire `tools/anonymize` (Rust bin ou script) : pseudos → `P0001…` de façon déterministe, Hero → `Hero` ;
- produire `fixtures/winamax/mtt/<format>/` ;
- compléter **`docs/formats/winamax.md`** : nommage des fichiers, encodage/BOM, en-têtes, toutes les lignes d'action, sections, summary, bounties, tickets, re-entries. Préciser si le nombre de joueurs restants ou les places payées apparaissent (impact §10.5), ainsi que les formats de titre de fenêtre si connus.

**CA :**
- Chaque type de ligne rencontré est listé avec un exemple réel anonymisé.
- La liste des inconnues restantes est rédigée et validée par Frédéric.

### M0-5 · Shell UI et design tokens · S · `DONE` — le 27/09.
- `ui/src/styles/tokens.css` (§16) : palette monochrome stricte, option couleurs sémantiques discrètes désactivée par défaut (`data-semantic-colors`). Polices Inter Variable et JetBrains Mono Variable embarquées via `@fontsource-variable/*` (locales, pas de CDN — R-NET).
- Layout (`ui/src/app/AppShell.tsx`) : barre latérale (icônes `lucide-react` + libellés), barre de filtres vide (placeholder, remplie en M6-1), barre d'état (statut import, mains du jour, dernière main, sélecteur de langue).
- Routeur : **TanStack Router** (file-based, `ui/src/routes/`), choisi pour la cohérence avec TanStack Query/Table déjà présents — décision validée avec Frédéric (absente de CLAUDE.md/PRD). Routes vides pour les 8 écrans (`ui/src/screens/`) + Logs, code-splittées automatiquement.
- i18next FR/EN branché (`ui/src/lib/i18n.ts`, `ui/src/locales/{fr,en}/common.json`) avec sélecteur de langue dans la barre d'état.
- Règle ESLint `i18next/no-literal-string` activée (`markupOnly`, désactivée sur les fichiers de test).

**CA :**
- Navigation fonctionnelle. ✅ (`just dev` : fenêtre « Graphite », 9 liens de la barre latérale, testé par Frédéric)
- Aucune chaîne en dur (règle ESLint `i18next/no-literal-string` active). ✅ (`pnpm lint` / `just check` verts)

---

## M1 — Parser Winamax (§8.1–8.3, `docs/formats/winamax.md`)

### M1-1 · Types de domaine `gr-core` · M · `DONE` — le 27/09.
Card, Rank, Suit, Street, ActionKind, Position, Money(cents), Chips, HandRecord, SeatInfo, ActionRecord, PotResult, TournamentSummary, KoType. `ActionRecord` porte aussi `pot: Option<PotKind>` (pot vise par un `collected`) et `shown_cards`/`shown_label` (pour `Shows`), afin de rester fidele au texte brut sans logique de calcul (celle-ci arrive avec `gr-parser-winamax` et `gr-stats`).

**CA :**
- Sérialisation serde. ✅ (roundtrip testé sur `ActionRecord`, `HandRecord`, `TournamentSummary`)
- Parsing et affichage des cartes (`"Ah"`). ✅ (`FromStr`/`Display` sur `Card`, erreurs typées via `thiserror`)
- Tests unitaires. ✅ (14 tests, `cargo clippy -p gr-core -- -D warnings` et `cargo fmt --check` verts)

### M1-2 · Trait `RoomParser` et détection · M · `DONE` — le 27/09.
`gr-parser-api` : trait `RoomParser` (`detect`/`parse_hand`/`parse_summary`), `Detection`/`Room`/`Language`, `ParseError`/`ParseErrorCode` (`UNKNOWN_LINE`, `CHIP_MISMATCH`), `strip_bom`. `gr-parser-winamax` : `WinamaxParser::detect` (signature commune main/summary `"Winamax Poker - Tournament"`). Repli Windows-1252 **non implémenté** : aucun fichier du corpus (620+ tournois) n'en a jamais eu besoin — à ajouter seulement si un cas se présente. `parse_hand`/`parse_summary` restent à implémenter (M1-3 à M1-6) ; `WinamaxParser` n'implémente donc pas encore le trait complet, seulement `detect`.

**CA :** les fichiers du corpus sont détectés `winamax` à 100 %. ✅ (test sur tous les fichiers commités de `fixtures/winamax/**`, 8 tournois)

### M1-3 · Découpage des mains et blocs incomplets · M · `DONE` — le 27/09.
`gr-parser-winamax::split_hand_blocks(text) -> (Vec<&str>, usize)` : decoupe sur le separateur `\n\n\n`, renvoie les blocs complets + l'offset (octets) où reprendre une lecture incrementale (PAR-3).

**CA :**
- Un fichier tronqué au milieu d'une main renvoie N mains complètes, plus un offset qui s'arrête avant la main incomplète. ✅
- Tests avec des troncatures à chaque ligne d'une main (property test). ✅ (troncature à chaque ligne de la 2e main **et** de la dernière main du fixture réel `space-ko/`, 117 mains)

### M1-4 · En-tête, table, sièges, blindes/antes · M · `DONE` (PAR-4/5/6) — le 27/09.
`WinamaxParser::parse_hand` (parsing manuel, sans dépendance `regex` — formats assez rigides pour s'en passer) : en-tête (nom, `HandId`, level, ante/SB/BB, date → epoch ms via un petit convertisseur maison, validé contre le timestamp Unix du `HandId` d'une vraie main), table (nom, ID tournoi, taille, bouton), sièges (pseudo, tapis, bounty). Actions/board/pots restent vides (M1-5) ; `dealt_in` vaut toujours `true` pour l'instant (l'exclusion des joueurs non distribués dépend du flux d'actions, affinée en M1-5).
**Bug découvert et corrigé au passage :** 6 des fixtures anonymisées en M0-4 avaient dérivé en CRLF dans ma copie de travail locale (le blob git était resté en LF, correct) — corrigé directement sur disque, sans impact sur le dépôt.

**CA :**
- Snapshots validés sur tout le corpus. ✅ (`insta`, un snapshot par fichier de mains — 9 fichiers, 1679 mains réelles + 1 main synthétique)
- Les pseudos avec espaces et caractères spéciaux sont couverts par un edge-case. ✅ `fixtures/winamax/edge-cases/special-pseudos/` — fixture **synthétique** (l'anonymisation ayant effacé ces caractères des pseudos réels dans tous les autres fixtures), pseudos fictifs avec espace (« Jean Dupont ») et points/tirets/underscores (« Marie-Claire.99_x »)

### M1-5 · Actions, streets, board, showdown, pots · M · `DONE` (PAR-7 à PAR-10) — le 27/09.
Parsing complet des actions (posts/folds/checks/calls/bets/raises/shows/collected, suffixe `and is all-in`), streets (board reconstruit en concatenant les groupes `[...]` de chaque en-tête `*** FLOP/TURN/RIVER ***`), pots (`PotResult.winners` en `Vec<(pseudo, part)>` pour gérer les pots partagés à parts inégales). `uncalled_excess` calculé par une **formule arithmétique générale** (écart entre les deux plus fortes contributions totales de la main) plutôt qu'en détectant le texte « side pot » — valable pour n'importe quel nombre de side pots, vérifié sur un cas réel multiway. Bug trouvé et corrigé en cours de route : le passage de `*** ANTE/BLINDS ***` à `*** PRE-FLOP ***` ne doit **pas** réinitialiser les mises de la street (les blindes restent la mise de référence pour les relances preflop) — seul le passage vers flop/turn/river en ouvre une nouvelle.

**CA :**
- Invariant de conservation PAR-11 vérifié sur 100 % du corpus. ✅ (9 fichiers, 1679+ mains réelles, aucune `ChipMismatch`/`UnknownLine`)
- Side pots corrects sur le fixture multiway (main 49 du fixture Space KO : `side pot 1` = excédent non suivi). ✅ (main pot 35015 + side pot 1 = 3195, `uncalled_excess` = 3195)
- Joueurs assis mais non distribués exclus (mains 1 et 2 du fixture Space KO). ✅
- Pots partagés (7 cas dans le fixture OBELISK) et heads-up à une table 3-max (`(small blind) (button)`). ✅ (7/7 détectés ; le heads-up ne demande aucun code dédié, il découle de l'ordre séquentiel des actions dans le texte)
- Calcul de l'excédent non suivi par main (champ `uncalled_excess`), utilisé par l'EV all-in (M5-4). ✅

### M1-6 · Parser de summaries · M · `DONE` (PAR-12, §8.6) — le 27/09.
`WinamaxParser::parse_summary` : découpage en blocs (un par entrée, séparés par une ligne vide), buy-in à 2 ou 3 composantes (`P€+F€` ou `P€+B€+F€`), les 3 formes de `You won` (prize seul / bounty seul / les deux), durée `Xh Ymin Zs` (tout sous-ensemble), place (suffixe ordinal ignoré). `RoomParser` est désormais **entièrement implémenté** pour `WinamaxParser` (detect + parse_hand + parse_summary tous présents).
**Précision de périmètre :** le « découpage des mains par `entry_no` » (réapparition du Hero après élimination) cité dans la CA relève en réalité de la corrélation mains↔summary, explicitement prévue en **M2-6** (« les re-entries sont comptées ») — `parse_summary` produit un `entry_no` par bloc (1, 2, … dans l'ordre du fichier), mais le rattachement aux mains individuelles n'est pas fait ici.

**CA :**
- Buy-in décomposé prize/bounty/fee. ✅ (y compris freeroll `0€+0€`)
- Summaries **multi-blocs** (un par entrée), suffixe ` - Late Registration`, `You won X€ + Bounty Y€` / `You won Bounty Y€` / ligne absente. ✅
- Découpage des mains par `entry_no` (réapparition du Hero après élimination). ⚠️ différé en M2-6 (voir précision de périmètre ci-dessus)
- Test chiffré : OBELISK → 2 entrées, coût 4,00 €, gains 52,19 €, profit +48,19 €, place 7. ✅ (exact, calculé à partir du `TournamentSummary` parsé)
- Tickets : uniquement quand le fixture sera fourni. ✅ (toujours aucun exemple, non implémenté — cf. Idées/à trier)
- Snapshots validés. ✅ (9 fichiers summary, `insta`)

### M1-7 · Robustesse et benchs du parser · M · `DONE` (PAR-14/15) — le 27/09. **M1 (Parser Winamax) est entièrement terminé.**
7 tests `proptest` (512 cas chacun) : octets/chaînes arbitraires sur `detect`/`parse_hand`/`parse_summary`/`split_hand_blocks`, troncature de la vraie main OBELISK à *tout* octet (pas seulement les frontières de ligne comme M1-3), et corruption caractère par caractère. **3 vrais risques de panique trouvés et corrigés** au passage (aucun n'était couvert par les tests précédents, qui n'utilisaient que des nombres réalistes) :
1. `Money`/`Chips` faisaient `+`/`-` sur `i64` bruts → overflow/underflow paniquent en debug avec des montants fuzzés énormes. Passés en arithmétique saturante (`saturating_add`/`saturating_sub`).
2. `parse_euros_to_cents` faisait `whole * 100 + cents` sans protection → passé en `checked_mul`/`checked_add` (renvoie `None`, donc une `ParseError`, plutôt que de paniquer).
3. `parse_duration_seconds` faisait `heures * 3600` sur `u32` sans protection → passé en `saturating_mul`/`saturating_add`.
4. Deux `expect()` restaient dans `parse_hand` (hors tests, violation de R-NOPANIC) sur le montant/pot d'un `Collected` — remplacés par un `if let` qui ignore silencieusement plutôt que de paniquer si l'invariant interne venait à être brisé.

**CA :**
- Fuzz léger (proptest) sans panique. ✅ (7 tests, voir ci-dessus)
- Bench `criterion` ≥ 5 000 mains/s mesuré sur la machine de Frédéric. ✅ **~30 600 mains/s** (29,5–31,7 k élém/s), mesuré sur le fixture réel OBELISK (328 mains, 3-max/re-entry) — largement au-dessus de la cible.
- Chaque `ParseError` porte un code et une ligne. ✅ (garanti par construction : `code`/`line_no` sont des champs non-optionnels de la struct)

**Durcissement post-M1 (M3-1, 28/09) — trouvé par le premier import réel de Frédéric (61 375 mains, 634 tournois) :** sur 3979 erreurs d'import remontées, 3 vrais bugs de grammaire identifiés et corrigés, chacun avec une fixture dédiée sous `fixtures/winamax/edge-cases/` (R-FORMAT) :
1. **Apostrophe dans le nom du tournoi** (`Hold'em [180 Max]`, `Deepstack Hold'em`) : la ligne `Table:` s'arrêtait à la première apostrophe pour trouver le guillemet fermant, tronquant le nom. ~1128 mains réelles affectées, le bug le plus impactant. Corrigé (`rfind("' ")` au lieu du premier `'`).
2. **Blindes sans ante `(SB/BB)`** au niveau 1 de certains freerolls (déjà noté « à observer » en §4.1, maintenant confirmé) : le parser n'acceptait que 3 composantes. Corrigé (2 ou 3 composantes acceptées, ante = 0 si absent).
3. **Pseudo contenant un mot d'action** (`Big Bets 99`) : la recherche du verbe par sous-chaîne (`rfind(" bets ")`) matchait à tort dans le pseudo lui-même avant d'atteindre le vrai verbe. Corrigé en profondeur : le pseudo est désormais isolé **en premier** par correspondance avec la liste des pseudos connus de la main (lignes `Seat N:`, toujours lues avant les actions), pas par recherche de verbe.

Non corrigé, noté dans « Idées / à trier » : ~2765 mains Omaha (`_real_omaha_pot-limit`) et quelques Expresso échouent encore proprement (`UNKNOWN_LINE`, aucune donnée corrompue) — hors périmètre V1 (D2), le PRD §6 prévoyait déjà que `detect()` les rejette silencieusement plutôt que de les tenter, jamais implémenté.

---

## M2 — Stockage, import en masse, logs (§8.4, §15, §13.10)

### M2-1 · Migrations SQLite initiales · M · `DONE`
DDL §15 en `0001_init.sql` ; PRAGMA WAL ; pool de lecture et writer unique.

**CA :**
- Base créée au premier lancement dans le dossier de données (ADR-007, mode portable compris). ✅ `gr-store::paths::resolve_data_dir` implémente la logique ADR-007 (dossier `graphite-data/` existant ou lecteur amovible → mode portable ; sinon `%LOCALAPPDATA%\Graphite\`, avec repli portable si la variable est absente), testée en pur (4 tests). `Store::open` crée le dossier de données et le fichier `graphite.db` s'il n'existe pas encore (test `creates_the_database_file_on_first_launch`, `creates_the_data_dir_when_it_does_not_exist_yet`).
- Tests de migration. ✅ `gr-store::migrate` : création de la table `schema_migrations`, application idempotente (`is_idempotent_when_run_twice`), et rejet d'une migration déjà appliquée mais modifiée (`rejects_a_tampered_already_applied_migration`, empreinte non cryptographique — protège R-SCHEMA contre une dérive silencieuse). PRAGMA `journal_mode=WAL`/`foreign_keys=ON`/`synchronous=NORMAL` appliqués à chaque connexion (writer + chaque connexion du pool `r2d2`), contrainte FK vérifiée par un test dédié. 12 tests au total, `cargo test/clippy/fmt --workspace` verts.

### M2-2 · Repositories et insertion par lots · M · `DONE`
Insertion `hands`, `hand_players` (sans flags de stats pour l'instant), `actions`, `hand_raw` (zstd) et `tournaments` provisoires.

**CA :**
- Dédoublonnage `UNIQUE(room, hand_id)` testé. ✅ `gr-store::repo::insert_hands` utilise `INSERT OR IGNORE` sur `hands` et lit `changes()` : une main déjà présente (même `room_id`/`room_hand_id`) est comptée dans `duplicates` et n'écrit ni `hand_players`, ni `actions`, ni `hand_raw` une seconde fois (testé avec une vraie main du corpus OBELISK, ré-insérée telle quelle).
- Transaction par lot de 500 mains. ✅ `BATCH_SIZE = 500` ; `insert_hands` découpe la tranche reçue en lots (`chunks(BATCH_SIZE)`), chacun dans sa propre transaction SQLite, avec récupération/création du tournoi provisoire (`status = 'PROVISIONAL'`) une fois par lot. Testé sur un lot fractionné en plusieurs transactions successives (aucune main perdue ni dupliquée).
- Insertion testée de bout en bout contre une vraie main parsée du corpus (`fixtures/winamax/mtt/space-ko-3max-itm-reentry/`) : `hands`, `hand_players`, `actions` et `hand_raw` (compressé zstd) tous peuplés et cohérents en nombre de lignes. `players`/`rooms` upsertés par `(room_id, screen_name)`/`code`. Positions, profondeurs, `hand_class`, `net_chips`, showdown et flags de stats restent volontairement hors périmètre (M4).

### M2-3 · Import en masse · M · `DONE`
Sélection de dossiers ou de fichiers, progression (événement IPC), annulation, rapport final.

**CA :**
- Import du corpus complet sans erreur. ✅ `gr-ingest::run_import` (nouveau crate) : découverte récursive des fichiers `.txt` (hors `_summary.txt`, docs/formats/winamax.md §2), parsing + insertion par lots via `gr-store`. Testé sur tout le corpus committé (`fixtures/winamax/`) : 0 échec, 0 doublon au premier passage.
- Réimport = 0 insertion, N doublons. ✅ Deuxième passage sur le même corpus : `hands_inserted = 0`, `hands_duplicate` = total de la première passe.
- Premier jet de ≥ 1 000 mains/s sur 100 000 mains synthétiques. ✅ **Validé le 28/09 une fois M2-4 livré** : test `gr-ingest::import::tests::perf_100k_synthetic_hands_imports_at_least_1000_hands_per_second` (ignoré par défaut, `cargo test -p gr-ingest --release -- --ignored perf_100k`) — **1430 mains/s** mesurées sur 100 000 mains synthétiques (100% insérées, 0 échec) sur la machine de dev (Celeron N5095A). Marge modeste (×1,4) au-dessus de la cible ; à surveiller lors de la campagne de perf M8-4.

Câblage : `gr-ingest` est un crate pur (testable, aucune dépendance Tauri) ; `src-tauri` expose `import_paths`/`cancel_import` (état `ImportState` géré via `app.manage`, `Store` ouvert au démarrage via `resolve_data_dir`+ADR-007) et émet `import://progress`. Annulation coopérative testée (`CancelToken`, arrêt avant le fichier suivant). Aucun écran ne consomme encore ces commandes (sélecteur de dossier/fichier still à faire en UI, cf. M3-1) : câblage backend uniquement à ce stade.

### M2-4 · `gr-synth` : générateur de mains synthétiques · M · `DONE`
Générateur de tournois cohérents au format Winamax, basé **exclusivement** sur les motifs documentés en M0-4, avec une graine déterministe.

**CA :**
- `just synth N=1000000` génère environ 1 M de mains parsables à 100 %. ✅ Exécuté réellement (`cargo run -p gr-synth --release -- --count 1000000 --out ./target/synth`) : **1 000 000 mains générées dans 4412 fichiers en ~20 s**. Parsabilité à 100% revalidée par un test dédié (`gr-synth::corpus::tests::one_million_synthetic_hands_are_100_percent_parsable`, ignoré par défaut vu son coût) : 1 000 000/1 000 000 mains parsées sans erreur par `WinamaxParser`.

Conception : PRNG interne déterministe (SplitMix64, pas de nouvelle dépendance) ; motif de main généré = un tour préflop où tous les joueurs se couchent sauf la grosse blinde (`P folds` puis `P collected N from pot`), littéralement observé dans le corpus réel (docs/formats/winamax.md §4.5/§4.6) et suffisant pour PAR-4 à PAR-11 (le parser ignore les lignes `Board:`/`Seat N: … won` du `*** SUMMARY ***`, non requises). Tailles de table (3/6/7-max), structures de blindes de niveau 1 (`3/10/20`, `25/100/200`, `40/175/350`) et tapis de départ (500, 20000) tirés exclusivement parmi des valeurs déjà documentées ou déjà utilisées comme fixture de test (R-FORMAT). Heads-up (bouton = petite blinde) généré et vérifié explicitement. Un tournoi = un fichier, une seule table, pas de re-entry ni de summary (hors périmètre de cette story).

### M2-5 · Logs et erreurs d'import · M · `DONE` (backend ; écran réalisé en M8-6 le 16/12)
`tracing` + rotation quotidienne, rétention 30 jours ; table `import_errors` ; écran Logs (visionneuse + onglet Erreurs d'import, avec les actions Reparser / Ignorer / Copier).

**Décision de périmètre (Frédéric, 28/09) :** backend complet et testé (`tracing`/rotation/rétention, `import_files`/`import_errors`, logique Reparser/Ignorer, commandes Tauri prêtes) ; l'écran React réel (visionneuse + onglet, boutons) est **différé à M6** (écrans), comme le reste des écrans — aucun outillage IPC (`specta`/`ts-rs`, `ui/src/lib/api.ts`) n'existe encore côté frontend, et sa mise en place mérite sa propre story plutôt que d'être improvisée ici. Les CA ci-dessous sont donc validés au niveau données/IPC (tests bout en bout Rust), pas visuellement dans l'écran (toujours un placeholder).

**CA :**
- Une main corrompue injectée apparaît dans l'onglet Erreurs. ✅ Validé au niveau données : `gr-ingest::import_one_file` consigne toute main/fichier en échec dans `import_errors` (via `gr-store::record_import_error`, avec `raw_excerpt` conservé) sans interrompre le reste de l'import (PAR-15). Testé de bout en bout (`a_corrupted_hand_is_recorded_in_import_errors`) : une main injectée avec une ligne invalide produit exactement 1 ligne `import_errors` (code `UNKNOWN_LINE`, statut `OPEN`, texte brut conservé).
- « Reparser » fonctionne après correction du parser. ✅ `gr-ingest::reparse_import_error` relit `raw_excerpt`, retente `WinamaxParser::parse_hand`, insère la main et marque l'erreur `RESOLVED` en cas de succès ; sinon rafraîchit le message et laisse `OPEN`. Testé (impossible de « corriger le parser » dans un test — on simule la même mécanique en corrigeant le texte source conservé, ce qui exerce exactement le chemin de code de l'action Reparser) : succès → `RESOLVED` + main insérée ; échec persistant → `OPEN` + message rafraîchi ; id inconnu → erreur typée.

Réalisé en plus des CA : `tracing`/`tracing-subscriber`/`tracing-appender` (fichier tournant quotidien dans `<data_dir>/logs/`, purge des fichiers >30 jours au démarrage, testée avec une horloge injectée) ; commandes Tauri `list_import_errors`/`reparse_import_error_cmd`/`ignore_import_error` prêtes (non consommées par l'UI). Build `cargo tauri build --no-bundle` validé avec le câblage complet.

### M2-6 · Rattachement des summaries et des tournois · M · `DONE` (§8.5). **M2 est intégralement terminé.**
**CA :**
- Un tournoi passe de `PROVISIONAL` à `COMPLETE` à l'import de son summary, quel que soit l'ordre d'import. ✅ `gr-store::summary_repo::attach_summary` crée le tournoi "provisoire" au besoin (summary arrivé avant toute main) via le même `get_or_create_tournament` que M2-2, met à jour buy-in exact/`ko_type`/`is_freeroll`/`entrants` et passe `status = 'COMPLETE'`. Testé dans les deux ordres (hands puis summary, et summary puis hands) sur le vrai fixture OBELISK, ainsi qu'en un seul `run_import` (hands + summary du même dossier).
- Les re-entries sont comptées. ✅ `tournament_entries.entries_count` = nombre de blocs du summary (2 pour OBELISK) ; gains = somme de tous les blocs (3479+1740 = 5219 centimes, conforme à `docs/formats/winamax.md` §5.3) ; place retenue = celle du dernier bloc (7e). `tournament_bullets` : une ligne par entrée (late_reg_bust, place, durée, gains). Rattachement idempotent (réattacher le même summary ne duplique ni l'entrée ni les bullets).
- Un tournoi sans summary passe `INCOMPLETE` après 24 h sans nouvelle main. ✅ `gr-store::Store::mark_stale_provisional_tournaments_incomplete(now_ms, stale_after_hours)` — fonction pure testée avec une horloge injectée (23h → toujours `PROVISIONAL`, 25h → `INCOMPLETE`), sans jamais rétrograder un tournoi déjà `COMPLETE`. Appelée une fois au démarrage de `src-tauri` (pas de tâche planifiée récurrente à ce stade — cohérent avec le watcher temps réel de M3-2 qui, lui, tournera en continu).

Extension du parser (M2-6) : `TournamentSummary.hero_pseudo` capture la ligne `Player : <pseudo>` déjà matchée mais jusqu'ici jetée par `gr-parser-winamax` — nécessaire pour savoir à quel joueur rattacher `tournament_entries`. Les 9 snapshots `insta` de summary régénérés (un seul champ ajouté, aucune régression).

Limite documentée (R-FORMAT) : le champ `Type` du summary ne distingue pas KO/PKO/Mystery/Space (les 4 valent littéralement `knockout`, docs/formats/winamax.md §5.2) ; `ko_type` n'est donc renseigné qu'en `KO`/`NONE` (présence ou non d'un bounty), pas dans le détail du sous-type — une heuristique sur le nom du tournoi serait non documentée. `prize_pool_cents`/`paid_places` restent `NULL` : la ligne `Prizepool` du summary n'est pas encore parsée (marquée « non utilisée pour l'instant » depuis M1-6) et les places payées n'apparaissent pas dans les summaries observés.

---

## M3 — Temps réel et sessions (§8.4)

### M3-1 · Assistant de premier lancement · M · `DONE` (UC1) — validé par Frédéric le 28/09 (détection + sélection d'un compte + import initial déroulés sans erreur jusqu'au résumé).
Détection de `%APPDATA%\winamax\documents\accounts\*\History`, choix des pseudos → profil Hero, import initial.

**CA :** un ami configure l'application en moins de 5 min sans aide. ✅ Test manuel via `just dev` par Frédéric (compte réel, 61 375 mains) : détection et choix du pseudo fluides, import complet sans blocage après correction du bug i18n et des 3 bugs parser réels ci-dessous.

Réalisé :
- `gr-ingest::detect_winamax_accounts` — scan de `accounts_dir`, un compte par sous-dossier ayant un sous-dossier `history` (casse tolérée insensible, §8.1 ⚠️), avec décompte de fichiers de mains déjà présents. Testé (dossier manquant, casse `History`, comptes sans historique ignorés, tri par pseudo).
- `gr-store::hero` — `hero_profiles`/`hero_accounts` (D19) : création de profil (un seul par défaut à la fois), rattachement de pseudo idempotent (réutilise `get_or_create_player_id` de M2-6), liste des profils. Table `settings` (clé/valeur) pour le flag « premier lancement terminé ».
- **Première infra IPC frontend** : `ts-rs` génère `ui/src/bindings.ts` (types `WinamaxAccountPayload`/`ImportProgressPayload`/`ImportSummaryPayload`) à chaque `cargo test -p graphite` (donc `just check`) ; `ui/src/lib/api.ts` encapsule les appels `invoke`/`listen`. `@tauri-apps/api` épinglé en `~2.11.1` pour rester sur la même mineure que le crate `tauri` (2.11.6) — `cargo tauri build` refuse sinon (« version mismatched Tauri packages »).
- Commandes Tauri : `detect_winamax_accounts`, `create_hero_profile_and_accounts`, `is_first_launch_complete`, `mark_first_launch_complete`. L'import initial réutilise `import_paths` (M2-3) tel quel, avec sa progression (`import://progress`).
- Écran `ui/src/screens/Setup.tsx` (route `/setup`) : détection → sélection des comptes (ou saisie manuelle si aucun détecté) → nom du profil → import avec barre de progression → résumé. `routes/index.tsx` redirige vers `/setup` tant que le premier lancement n'est pas terminé (dégrade silencieusement vers l'accueil si l'appel IPC échoue, ex. hors contexte Tauri).

Limites documentées (simplifications volontaires, périmètre M3-1 uniquement) :
- L'assistant s'affiche dans l'`AppShell` normal (barre latérale visible) plutôt que dans une mise en page dédiée sans navigation — accepté pour rester dans le budget de cette story.
- Aucun sélecteur de dossier manuel (dialogue de fichiers) si la détection automatique échoue : seule une saisie de pseudo est proposée, sans import associé.
- `ImportSummaryPayload` (Tauri) a été complété avec `summaries_attached`/`summaries_failed`, oubliés lors du câblage initial de M2-6.

**Bug réel trouvé par le premier test manuel de Frédéric (28/09) :** l'import semblait « ne plus rien faire » après « Import en cours... ». Cause : `ui/src/lib/i18n.ts` utilise le plugin `i18next-icu` (format ICU MessageFormat, accolades simples `{var}`), alors que toutes les clés de traduction — y compris `statusBar.handsToday`/`lastHand` de M0-5, jamais vraiment testées à l'affichage — utilisaient la syntaxe i18next par défaut `{{var}}`. Résultat : aucune substitution, le texte brut `{{count}}` s'affichait tel quel, y compris dans la barre de progression de l'import (`setup.importProgress`), ce qui donnait l'impression d'un blocage alors que l'import continuait probablement en tâche de fond (CPU actif observé). Corrigé dans les deux locales (fr/en), plus un test de régression dédié (`ui/src/lib/i18n.test.ts`, 6 cas dont un avec apostrophe française pour vérifier que `l'import`/`aujourd'hui` ne perturbent pas le parseur ICU — confirmé sans problème). Petits polish associés : attributs `name`/`autoComplete` sur les champs du formulaire (warning navigateur).

**2e bug réel trouvé après réinitialisation manuelle de `first_launch_completed` (28/09) :** rejouer l'assistant avec un profil déjà existant en base levait `erreur SQLite: UNIQUE constraint failed: hero_profiles.name` (`create_hero_profile` faisait un `INSERT` simple sans gérer le conflit). Corrigé en rendant `create_hero_profile` idempotent (`ON CONFLICT(name) DO UPDATE`, réutilise l'id existant) ; ce même crash aurait pu survenir après toute interruption réelle entre la création du profil et le marquage « premier lancement terminé », pas seulement après un reset manuel. Test de régression ajouté.

### M3-2 · Watcher temps réel · M · `DONE` — le 28/09. CA complet mesuré : 2376 mains sur 12 fichiers/10 min, **p95 = 62 ms** (max 248 ms, cible < 2 s), 0 perte, 0 doublon.
`notify` + polling de secours (2 s) ; lecture incrémentale par offset ; backoff sur fichier verrouillé ; gestion de la troncature et du renommage.

**Décisions validées par Frédéric avant implémentation** (nouvelle dépendance + architecture, `CLAUDE.md` §2.8) :
- Dépendance `notify` (8.2, watcher natif `ReadDirectoryChangesW` sous Windows) ajoutée à `gr-ingest`, aucun appel réseau.
- Nouvelle clé `settings.watched_roots` (JSON) : les dossiers choisis à la fin de l'assistant M3-1 sont persistés et réarment le watcher à chaque démarrage de l'app (rien ne le faisait avant M3-2).

**Réalisé :**
- `gr-store::import_log` — `import_files.last_offset` (colonne déjà prévue au schéma M2-1 mais jamais alimentée) : `get_import_file_progress`/`update_import_file_progress`/`list_tracked_hand_file_paths`/`mark_import_file_missing`.
- `gr-ingest::import` — extraction de `insert_blocks` (parsing + insertion d'une liste de blocs déjà découpés), partagée entre l'import en masse (`import_one_file`, M2-3, inchangé) et la nouvelle lecture incrémentale.
- `gr-ingest::incremental::import_incremental_file` — lit uniquement les octets ajoutés depuis `last_offset` (`split_hand_blocks` renvoie déjà l'octet du dernier bloc complet, M1-3, jusqu'ici ignoré par l'import en masse qui relit tout à chaque fois) ; fichier tronqué/réécrit (taille < offset connu) → relecture complète depuis 0 (dédoublonnage `UNIQUE(room_id, room_hand_id)`, sans risque) ; fichier verrouillé → 2 tentatives rapprochées (100 ms, 300 ms) puis abandon pour ce passage.
- `gr-ingest::watch::spawn_watcher` — un seul thread de fond : reveil sur le premier évènement `notify` reçu OU au plus tard après 2 s (polling de secours), les deux déclenchent le même passage (redécouverte + lecture incrémentale par fichier). Fichiers disparus du scan disque (renommage/suppression) → `import_files.status = 'MISSING'`, mains conservées ; un fichier qui réapparaît au même chemin repasse `OK` automatiquement (`upsert_import_file`).
- `src-tauri::watch` — `set_watched_roots` (commande IPC, persiste + démarre le watcher immédiatement, sans attendre un redémarrage) appelée par `Setup.tsx` juste après l'import initial ; `start_from_persisted_roots` relit `watched_roots` au démarrage de l'app. Évènement `hands://new` (`HandsNewPayload`) émis uniquement quand `hands_inserted > 0` — pas encore consommé côté UI (la barre d'état réelle est le périmètre de M3-3).
- Tests : `gr-store` (4 nouveaux, offset/missing), `gr-ingest::incremental` (5, dont troncature et bloc partiel non consommé), `gr-ingest::watch` (4 unitaires + 1 test CA "smoke" rapide non ignoré + 1 test CA complet `#[ignore]` fidèle à l'énoncé : 12 fichiers, 1 main/3 s, 10 min réelles, `cargo test -p gr-ingest --release -- --ignored watcher_meets_the_m3_2`).

**Écarts documentés par rapport à l'énoncé PRD §8.4 :**
- Le backoff « 100 ms → 2 s » sur fichier verrouillé est réparti sur deux échelles plutôt qu'une seule boucle bloquante : 2 tentatives rapprochées (100 ms, 300 ms) dans `import_incremental_file` pour absorber une écriture Winamax en cours, puis le polling de secours du watcher (au plus 2 s) fournit la suite naturellement au passage suivant — évite qu'un fichier récalcitrant bloque le thread du watcher (et donc la latence des 11 autres fichiers) jusqu'à 5 s.
- Le filtre PRD « fichiers modifiés depuis moins de 12h » (optimisation du polling) est remplacé par une comparaison taille-disque-courante vs `last_offset` connu (`import_incremental_file` retourne immédiatement si égales) : plus précis (détecte toute reprise d'écriture, même sur un vieux fichier), et déjà suffisant en pratique (un historique Winamax de plusieurs centaines de fichiers reste un `read_dir` + quelques stats bon marché toutes les 2 s).
- CA « CPU < 10 % en moyenne » non mesuré automatiquement (mesure fiable et portable du temps CPU d'un test Rust hors périmètre raisonnable de cette story) — à vérifier par Frédéric via le Gestionnaire des tâches pendant une session réelle, comme le CA manuel de M0-2.

### M3-3 · Tray et barre d'état · S · `DONE` — le 29/09.
Icône dans la zone de notification (Pause/Reprendre import, Ouvrir, Quitter) ; barre d'état avec le statut d'import, les mains du jour et la dernière main ; priorité processus Below Normal (§6.2).

**CA :** fermer la fenêtre garde l'import actif (option). ✅ Validé par Frédéric via `just dev` le 29/09 : fermeture de la fenêtre = masquage (pas de fermeture réelle) tant que la bascule est cochée, priorité Below Normal confirmée visible dans le Gestionnaire des tâches.

**Non re-vérifié visuellement (couvert par les tests unitaires uniquement) :** le menu tray "Pause/Reprendre l'import" — aucun écran ne montre encore de mains ou d'activité d'import (les écrans de données arrivent en M6), Frédéric n'a donc pas pu observer d'effet visible en cliquant dessus. La logique elle-même n'est pas nouvelle : `pause`/`resume` appellent directement `WatcherHandle::stop`/`spawn_watcher`, déjà testés dans M3-2. À revalider visuellement une fois un écran affichant l'activité d'import disponible (ex. Accueil ou Mains, M6).

**Décisions validées par Frédéric avant implémentation** (ambiguïté PRD, `CLAUDE.md` §2.8) :
- Priorité Below Normal appliquée **inconditionnellement** au démarrage plutôt que seulement "pendant le jeu" — `gr-winmon` (détection de fenêtre Win32) reste vide, une détection en direct aurait élargi le périmètre au-delà de cette story.
- Fermer la fenêtre **masque par défaut** (garde le watcher actif) ; une bascule cochable dans le menu tray lui-même ("Garder actif en arrière-plan à la fermeture") permet de repasser en fermeture réelle — pas d'écran Paramètres dédié (prévu seulement en M8), le tray sert de surface d'option pour ce seul réglage.

**Complément du 29/09 (retour de Frédéric après test manuel) :** rien n'indiquait à l'utilisateur, au premier masquage, que l'app continuait de tourner. Tentative initiale avec `tauri-plugin-notification` abandonnée : la crate exige `tauri >= 2.12` alors que le projet est épinglé en `2.11.6`, ce qui aurait forcé une montée de version de `tauri` (et du paquet npm `@tauri-apps/api` assorti, cf. contrainte connue depuis M3-1) pour une simple notification — bien plus large que prévu. Implémenté sans nouvelle dépendance : au premier masquage, la fenêtre reste visible et `src-tauri::tray` émet `tray://first-hide-notice` ; le composant React `TrayFirstHideNotice` affiche un mot d'explication (i18n, R-I18N respecté) et ne masque la fenêtre qu'une fois acquitté (`mark_tray_notice_shown`, flag `settings` définitif). Plus jamais réaffiché ensuite.

**Réalisé :**
- `gr-store::status` — `count_hero_hands_since`/`latest_hero_hand_played_at` (sur `hands.hero_player_id`/`played_at`, déjà en base depuis M1/M2, jamais interrogés jusqu'ici).
- `src-tauri::watch` — `WatcherRunState` (Idle/Active/Paused) suivi à côté de la poignée du watcher ; `pause`/`resume` réutilisent `WatcherHandle::stop`/`spawn_watcher` de M3-2 sans rien dupliquer.
- `src-tauri::status::get_status_snapshot` — instantané barre d'état (mains aujourd'hui, dernière main, statut watcher) ; `since_ms` (minuit local) calculé côté UI, le backend ne connaît que l'UTC (R-MONEY). Bug ts-rs évité : `i64` est mappé en `bigint` par défaut alors que l'IPC Tauri sérialise en JSON (donc en `number` côté JS) — annoté `#[ts(type = "number")]`.
- `src-tauri::tray` — icône système (id fixe pour pouvoir reconstruire le menu après chaque action), menu Ouvrir/Pause-Reprendre/bascule "garder actif"/Quitter, clic gauche sur l'icône = Ouvrir. Interception `WindowEvent::CloseRequested` → masque la fenêtre au lieu de la fermer tant que la bascule est active.
- `src-tauri::priority::set_below_normal` — `SetPriorityClass`/`BELOW_NORMAL_PRIORITY_CLASS` via `windows-sys` (nouvelle dépendance ciblée `cfg(windows)` uniquement, réutilise une version déjà présente transitivement).
- `ui/app/AppShell.tsx` — barre d'état enfin branchée sur de vraies données (`statusBar.handsToday`/`lastHand`/`importIdle`|`importActive`|`importPaused` n'affichaient que des placeholders statiques depuis M0-5) ; rafraîchie sur `hands://new` (TanStack Query, `invalidateQueries`) et toutes les heures en secours.
- Tests : `gr-store::status` (2), `AppShell.test.tsx` corrigé (manquait `QueryClientProvider`, révélé par le nouveau `useQuery`) + fix d'une rejection non attrapée de `onHandsNew` hors contexte Tauri (tests/aperçu navigateur).

### M3-4 · Sessions · S · `DONE` (§9.3, H3) — le 29/09.
**CA :** regroupement avec seuil paramétrable ; recalcul correct lors d'un import hors ordre. ✅

**Réalisé :**
- `gr-store::sessions::recompute_hero_sessions` — recalcul **intégral** (pas incrémental) des sessions d'Hero à chaque appel : plus simple, et garantit "recalcul correct lors d'un import hors ordre" par construction (le regroupement ne dépend que de l'ordre chronologique final des mains via l'index déjà présent `ix_hands_played_at`, jamais de leur ordre d'insertion). Seuil `settings.session_gap_minutes` (30 par défaut, paramétrable dès maintenant même sans écran Réglages — M8) ; "plus de N minutes" (PRD) : un écart de exactement N minutes ne casse pas la session.
- Rattachées au profil Hero par défaut au moment de M3-4 ; **revu en M3-5** pour boucler sur chaque profil et filtrer via `hero_accounts` (voir plus bas), sans changer l'algorithme de regroupement lui-même.
- `hands`/`tournaments` (distinct) par session : triviaux, sous-produit du regroupement. `max_tables` : **approximation documentée** — nombre de tables distinctes vues pendant la session, pas un vrai calcul de chevauchement temporel (on ne connaît que l'instant de chaque main, pas sa durée). `profit`/`EV` cités par le PRD comme métriques de session ne sont **pas stockés** (cohérent avec le schéma existant depuis M2-1, qui ne les prévoyait déjà pas) : à calculer en jointure au moment de l'affichage (écran Sessions, M6), pas dénormalisés ici.
- Appelé une fois par lot après `run_import` (import en masse, M2-3) et après chaque passage du watcher ayant inséré au moins une main (M3-2) — jamais par fichier, pour ne pas payer le recalcul plusieurs fois inutilement.
- Perf (R-PERF, la story touche l'import) : le recalcul ajoute un `UPDATE ... WHERE id IN (...)` par lot de 500 mains plutôt qu'un par main (optimisation appliquée après une première mesure ligne-par-ligne). Débit mesuré sur 100k mains synthétiques (`gr-synth`, avec profil Hero pour que le recalcul s'exécute réellement) : **~1220-1330 mains/s** selon les runs (bruit de mesure sur cette machine sous charge répétée), contre 1430 mains/s sans recalcul de sessions (M2-4). Reste largement au-dessus de la cible PRD/BACKLOG (≥1000 mains/s).
- Tests : `gr-store::sessions` (9, dont les deux scénarios hors-ordre explicites — backfill isolé et backfill comblant un écart entre deux sessions existantes, qui doit les fusionner), `gr-ingest` (1, câblage bout-en-bout de `run_import`).

### M3-5 · Profils Hero multi-pseudos · M · `DONE` (D19) — le 29/09. **M3 est intégralement terminé.**
**CA :**
- Création et modification de profils. ✅
- Toutes les requêtes Hero filtrent par `hero_accounts` du profil sélectionné. ✅

**Décisions validées par Frédéric avant implémentation** (ambiguïté PRD — aucun écran Paramètres/Filtres réel n'existait encore, `CLAUDE.md` §2.8) :
- Interface minimale dans l'écran **Paramètres** (remplace son placeholder depuis M0-5) plutôt que d'attendre M6 (panneau de filtres complet, §11) ou M8 (reste de Paramètres) : cohérent avec le PRD (§13.10 place déjà "profils Hero et pseudos" sous Paramètres).
- Un seul profil suffit en pratique aujourd'hui (confirmé par Frédéric) : pas de sélecteur multi-profils proéminent construit, mais le filtrage par `hero_accounts` est correctement implémenté dès maintenant pour que plusieurs profils fonctionnent sans retouche future.

**Réalisé :**
- `gr-store::hero` — `rename_hero_profile`, `unlink_hero_account` (détache un pseudo, sans toucher aux mains déjà importées ni à leur `hero_player_id`), `list_hero_account_pseudos`. `create_hero_profile`/`link_hero_account`/`list_hero_profiles` inchangés (M3-1).
- `gr-store::status` et `gr-store::sessions` **revus** pour filtrer par profil via `hero_accounts` plutôt que par "profil par défaut" (M3-3/M3-4) ou "n'importe quel siège Hero" global : `count_hero_hands_since`/`latest_hero_hand_played_at` prennent désormais un `profile_id` explicite ; `recompute_hero_sessions` boucle sur **tous** les profils existants et donne à chacun son propre découpage en sessions indépendant (une main d'un autre profil n'y compte jamais). Comportement inchangé pour l'usage réel actuel (un seul profil, tous ses pseudos déjà rattachés via l'assistant M3-1).
- `src-tauri::hero_profiles` — nouveau module : `list_hero_profiles_cmd` (profils + pseudos), `get_active_hero_profile_id`/`set_active_hero_profile_id` (nouveau réglage `settings.active_hero_profile_id`, retombe sur le profil par défaut si absent/invalide), `create_hero_profile_cmd`, `rename_hero_profile_cmd`, `add_hero_pseudo_cmd`, `remove_hero_pseudo_cmd`. `status::get_status_snapshot` (M3-3) résout désormais le profil actif en interne au lieu de scanner tous les profils sans distinction.
- `ui/screens/Settings.tsx` — remplace le placeholder par une vraie section "Profils Hero" : liste des profils avec leurs pseudos, sélection du profil actif (bouton radio), renommage, ajout/retrait de pseudo, création d'un nouveau profil. Pas de test dédié (même limite que `Setup.tsx` : pas d'infrastructure de mock IPC dans le projet) — CA à valider par Frédéric via `just dev`.
- Perf (R-PERF, la story touche les requêtes utilisées par l'import) : la jointure `hero_accounts` ajoutée au recalcul de sessions n'a pas d'impact mesurable au-delà du bruit déjà observé en M3-4 — ~1185 mains/s sur 100k mains synthétiques (contre ~1220-1330 en M3-4), toujours au-dessus de la cible ≥1000 mains/s.

---

## M4 — Moteur de stats (§10)

### M4-1 · Positions et profondeurs · M · `DONE` (§10.3, §10.4) — le 29/09. M4 démarré.
**CA :**
- Positions correctes de 2 à 10 joueurs (tests table-driven). ✅ (2 à 9, voir décision ci-dessous)
- bb joueur et effectifs. ✅
- Tranches configurables. ✅

**Décision validée par Frédéric avant implémentation** (le CA mentionne "10 joueurs", mais l'enum `Position` posée en M1-1 n'a que 9 étiquettes distinctes — BTN/SB/BB + UTG/UTG+1/UTG+2/LJ/HJ/CO — et le corpus de fixtures ne dépasse pas 7-max) : confirmé que 9-max est le vrai plafond sur Winamax, jamais 10. Implémenté rigoureusement pour 2 à 9 joueurs ; au-delà, `assign_positions` renvoie une map vide plutôt que d'inventer une 10ᵉ position (R-NOPANIC : pas de panique, juste un résultat vide).

**Réalisé (nouveau crate `gr-stats`, premier code réel) :**
- `gr-stats::position::assign_positions` — rotation des sièges **distribués** (`SeatInfo::dealt_in`) à partir du bouton (sens horaire = numéros de siège croissants, confirmé sur deux vrais fixtures : 6-max `mtt/classic-itm/` bouton 3→SB 4→BB 5→UTG 6, et 7-max `mtt/final-table-heads-up/` bouton 4→SB 5→BB 6→UTG 7). Convention de réduction du nombre de positions nommées quand la table rétrécit de 9 à 4 joueurs (aucune règle explicite dans le PRD au-delà du cas 3-max) déduite et vérifiée cohérente avec les deux seuls points d'ancrage donnés : le cas **3-max** explicite du PRD (aucune position du milieu) et la convention **6-max** universellement admise (UTG, HJ, CO) — ordre de retrait : LJ, UTG+2, UTG+1, HJ, CO. 11 tests table-driven (2 à 9 joueurs, sièges non distribués exclus, tables >9 dégradées proprement).
- `gr-stats::depth::depth_bb`/`depth_bracket_label` — bb joueur (tapis / bb) et bb effectifs (min(tapis du joueur, plus gros tapis adverse **distribué**) / bb, PRD §10.3 littéral). Tranches par défaut du PRD (`<10`, `10-15`, ... `100+`, bornes basses incluses/hautes exclues) exposées via `DEFAULT_DEPTH_BRACKETS`, mais la fonction accepte n'importe quelle liste de bornes triée (CA "tranches configurables"). 8 tests.
- Limite connue non traitée (jamais observée dans le corpus, PRD la mentionne comme cas particulier) : le **bouton mort** (`button_seat` absent des sièges distribués) — `assign_positions` renvoie une map vide dans ce cas plutôt que d'inventer un comportement ; à traiter si un exemple réel apparaît (même pattern que les autres inconnues du corpus, cf. « Idées / à trier »).
- Portée volontairement limitée à des fonctions pures dans `gr-stats` : le câblage dans `hand_players` (colonnes `position`/`stack_bb`/`eff_stack_bb`/`depth_bucket`/...) est explicitement le périmètre de **M4-3**, pas de M4-1 (déjà indiqué par son propre CA "Colonnes hand_players remplies à l'import").

### M4-2 · DSL de test `hand!{}` · M · `DONE` — le 29/09.
Construction concise de mains de test pour `gr-stats`.

**Réalisé :**
- `gr-stats/tests/support/mod.rs` — macro `hand!{}` (`#[macro_export]` depuis un module `tests/` : visible sans import dans tout fichier de `gr-stats/tests/*.rs` faisant `mod support;`, vérifié empiriquement). Postes d'ante/blindes **générés automatiquement** à partir de `button`/`sb`/`bb`/`ante` et des sièges (réutilise `gr_stats::sb_bb_seats`, nouvelle fonction extraite de M4-1) : seules les actions volontaires (fold/call/raise/check/shove) sont à fournir dans `preflop`, exactement ce dont les flags préflop (M4-3) ont besoin.
- Portée volontairement limitée au préflop pour l'instant (M4-3 n'en a besoin que pour ça) ; à étendre avec des rues postflop quand M4-4 en aura besoin.
- Tests du DSL lui-même (6, `gr-stats/tests/hand_macro.rs`) : ordre des postes générés, ante, détection de `hero_pseudo`, montants des actions volontaires, `shove` marqué all-in, `check` de la BB.

### M4-3 · Flags préflop · M · `DONE` — le 29/09.
VPIP, PFR, RFI, LIMP, OSHOVE, 3B, F3B, 4B, ATS, FSTEAL (SB/BB), RSTEAL, et la ligne préflop synthétique.

**CA :**
- 3 tests minimum par stat (positif, négatif, pas d'opportunité).
- Colonnes `hand_players` remplies à l'import (migration `0002`).

**Réalisé :**
- `gr-stats/src/preflop.rs` — une fonction pure par stat (CLAUDE.md §6), `compute_<code>(hand: &HandRecord, pseudo: &str) -> StatFlag` (`{opp, act}`) : `compute_vpip`, `compute_pfr`, `compute_rfi`, `compute_limp`, `compute_oshove`, `compute_3b`, `compute_f3b`, `compute_4b`, `compute_ats`, `compute_fsteal`, `compute_rsteal`. Reconstruit en interne une chronologie des décisions volontaires préflop (`raises_before`/`entrants_before` par décision) partagée par toutes les fonctions, sans jamais l'exposer publiquement. `preflop_line(hand, pseudo) -> Option<String>` pour la ligne synthétique (ex. `RFI`, `RFI-F3B`, `CALL-OPEN`, `SQZ` — les 4 exemples de l'annexe schéma valident exactement l'algorithme retenu). 31 tests (`gr-stats/tests/preflop_flags.rs`, DSL `hand!{}` de M4-2), ≥ 3 par stat.
- `gr-stats::position::position_group` (EP/MP/LP/Blinds, PRD §10.4), 9 tests.
- **Décision technique (pas d'ambiguïté nécessitant validation, cf. CLAUDE.md §2.8) :** pas de migration `0002` — les colonnes de `hand_players` visées par cette story (`position`, `position_group`, `stack_bb`, `eff_stack_bb`, `depth_bucket`, `eff_depth_bucket`, `preflop_line`, et les paires `vpip_opp/vpip`, `pfr`, `rfi_opp/rfi`, `limp`, `oshove`, `tb_opp/tb`, `f3b_opp/f3b`, `fb_opp/fb`, `ats_opp/ats`, `fsteal_opp/fsteal`, `rsteal`) existent déjà intégralement dans `0001_init.sql` (schéma initial complet, PRD annexe). Seul `insert_hand_players` (`gr-store/src/repo.rs`) les laissait `NULL` faute de moteur de stats disponible (M2-2). Le CA visait donc le *remplissage*, pas une modification de schéma (R-SCHEMA ne s'applique pas ici) ; la mention « migration 0002 » dans le CA d'origine anticipait un besoin qui s'avère déjà couvert.
- `gr-store/src/repo.rs::insert_hand_players` calcule et insère désormais toutes ces colonnes à l'import, via `gr-stats` (un seul `assign_positions` par main, pas par siège). Profondeur : mode effectif ET joueur stockés tous les deux (`DepthMode::Player`/`Effective`, tranches `DEFAULT_DEPTH_BRACKETS` du PRD) — rendre le mode/les tranches configurables en Paramètres est explicitement hors périmètre (aucune UI de stats n'existe encore, cf. M3-3/M3-5).
- Nouveau test d'intégration `repo::tests::hand_players_have_preflop_stats_computed_at_insertion` (fixture réelle OBELISK 3-max) : vérifie que `position`/`position_group`/`vpip_opp`/`stack_bb` ne sont plus `NULL` après import.
- Perf (R-PERF, import touché) : avant M4-3 (M3-5) ~1185–1330 mains/s (bruit machine documenté) ; après M4-3, mesuré 1245 mains/s sur le corpus synthétique 100k, recalcul de sessions + flags préflop inclus — dans la même fourchette de bruit, toujours très au-dessus de la cible ≥ 1000 mains/s (M2-3).

### M4-4 · Flags postflop · M · `DONE` — le 29/09.
CBF, CBT, FCBF, WTSD, W$SD, WWSF, compteurs AF/AFQ.

**CA :** idem M4-3.

**Réalisé :**
- `gr-stats/src/postflop.rs` — `compute_cbf`, `compute_cbt`, `compute_fcbf`, `compute_wtsd`, `compute_wsd`, `compute_wwsf` (`StatFlag`), plus `compute_postflop_counts` (compteurs bruts `bets/raises/calls/folds/checks`, PRD "compteurs AF/AFQ" — le ratio lui-même s'agrège sur un échantillon de mains, pas sur une seule, donc hors périmètre d'une fonction par main). 22 tests (`gr-stats/tests/postflop_flags.rs`), ≥ 3 par stat.
- **Comment savoir si une main est allée à l'abattage**, déduit du format (`docs/formats/winamax.md` §4.4/§4.5) plutôt que supposé : la section `*** SHOW DOWN ***` du texte brut n'existe que si la main est réellement révélée ; ses actions (`Shows`/`Collected`) sont les seules taguées `Street::Showdown` par le parser (confirmé en lisant `crates/gr-parser-winamax/src/hand.rs`) — un pot remporté sans abattage garde le `Street` de la dernière rue jouée. Donc : main allée à l'abattage ⇔ `hand.actions` contient une action `Street::Showdown`. Fonctionne même sur un runout all-in sans aucune action postflop enregistrée (`*** FLOP/TURN/RIVER ***` listées sans action, §4.4) : testé explicitement (`wtsd_applies_to_an_all_in_runout_with_no_postflop_actions`).
- DSL `hand!{}` étendu au postflop (M4-2 avait prévu cette extension) : `gr-stats/tests/support/postflop.rs`, un module **frère** de `support/mod.rs` (inclus uniquement par `postflop_flags.rs` via `#[path]`), pas une extension de la grammaire de la macro `hand!{}` elle-même (qui reste preflop-only) — `with_postflop(hand, board, actions, winners)` complète une main déjà construite. Décision technique motivée par `clippy::dead_code` (`-D warnings`) : chaque fichier de test est son propre binaire ; des helpers postflop dans `support/mod.rs` partagé auraient été signalés "jamais utilisés" par `hand_macro.rs`/`preflop_flags.rs`, qui ne testent que le préflop.
- `gr-store/src/repo.rs::insert_hand_players` remplit désormais aussi `saw_flop/saw_turn/saw_river`, `went_sd/won_sd/won_hand`, `cbf_opp/cbf`, `cbt_opp/cbt`, `fcbf_opp/fcbf`, `pf_bets/pf_raises/pf_calls/pf_folds/pf_checks` — même décision que M4-3 (pas de migration, colonnes déjà présentes dans `0001_init.sql`). Extraction d'un `SeatStats`/`compute_seat_stats` (`clippy::too_many_lines` sur `insert_hand_players` sinon, 48 colonnes au total désormais). Nouveau test d'intégration `hand_players_have_postflop_stats_computed_at_insertion` : valeurs exactes (pas seulement non-`NULL`, ces colonnes sont des booléens/compteurs toujours renseignés) vérifiées à la main sur la fixture réelle OBELISK (Hero relance preflop, checke le flop après un check adverse, checke le turn, suit la rivière, abattage perdu).
- Perf (R-PERF, import touché) : 1166 mains/s mesurées sur le corpus synthétique 100k (contre 1166–1330 sur les mesures M4-3/M3-5 précédentes, bruit machine), toujours au-dessus de la cible ≥1000/s. **Mise en garde documentée dans le test lui-même** : `gr-synth` ne génère que le motif "tout le monde se couche sauf la BB" (jamais de flop, PRD/BACKLOG M2-4) — cette mesure ne couvre donc que le coût des flags préflop et le chemin de sortie rapide des flags postflop (`saw_street`/`last_preflop_raiser` retournent tôt sans board), pas un parcours réel de rues postflop avec board/actions. Étendre `gr-synth` à des mains multi-rues est hors périmètre de cette story (proposé dans « Idées / à trier » si un bench plus réaliste est jugé utile avant M4-4+).

**Bug réel trouvé et corrigé le 30/09 (retour de Frédéric via `just dev`/`just dev-full` en testant M7-6/M7-7)** : la colonne « Position » de l'écran Mains affichait des tirets et l'écran Rapports (M7-1) n'affichait aucune donnée pour les mains réelles de Frédéric. Cause : ces mains ont été importées le 28/09 via M2-3, **avant** que M4-3/M4-4 (29/09) ne câblent le calcul de `position`/`position_group`/tous les flags préflop-postflop/EV all-in dans `insert_hand_players` — exactement le même écueil que `net_chips` (M6-3) et `hand_class` (M7-7) avant leurs propres correctifs, mais jamais rattrapé pour ces colonnes-ci faute de backfill dédié. Corrigé par un nouveau `gr-store::backfill::backfill_seat_stats` (marqueur `hand_players.position_group IS NULL`, réutilise directement `repo::compute_seat_stats` — la même fonction que l'import normal, rendue `pub(crate)` — donc aucune divergence possible entre les deux chemins), lancé dans un thread séparé au démarrage comme les deux autres retro-remplissages. **Note** : un siège « assis mais non distribué » (7 cas par fichier dans le corpus réel, `docs/formats/winamax.md` §4) garde `position_group` à `NULL` à vie par construction — ce marqueur resélectionnera ces mains à chaque démarrage, sans conséquence (retraitement idempotent et peu coûteux, même acceptation que `hand_class`).

### M4-5 · Phases du tournoi · M · `BLOCKED(différé en V2, décision Frédéric le 29/09)` (§10.5)
Méthode A (profils de structure) basée sur la structure `Levels` du summary, et méthode B (estimation par interpolation, car les places payées et les joueurs restants sont absents) ; choix dans les paramètres.

**CA :**
- Les deux colonnes sont remplies.
- La méthode B est marquée « estimation » si elle est interpolée.

**Décision (29/09) :** différé en V2. En creusant la story avant de l'implémenter, deux points non triviaux sont apparus : (1) la méthode A suppose la structure `Levels` du summary parsée en données structurées (durée par niveau) — elle ne l'est pas encore aujourd'hui (`gr-parser-winamax::summary` ignore actuellement cette ligne, `_levels_line` jamais exploitée) ; (2) le PRD ne donne aucune borne par défaut pour Early/Middle/Late en méthode A (contrairement à la méthode B qui a 300 %/150 %/100 % explicites) — les inventer serait un choix produit, pas un détail d'implémentation. Frédéric préfère reporter les deux décisions (parser `Levels` maintenant ou pas, bornes par défaut) à la V2 plutôt que de les trancher maintenant. `hands.phase_by_level`/`phase_by_players`/`players_left_est` restent `NULL` jusque-là (colonnes déjà prévues dans `0001_init.sql`, comme M4-3/M4-4).

### M4-6 · Compteurs incrémentaux `player_stat_counters` · M · `BLOCKED(différé en V2, décision Frédéric le 29/09)` (§10.7)
**CA :**
- Compteurs = recalcul complet (test d'équivalence sur le corpus).
- Lecture de 10 joueurs < 20 ms.
- Job de reconstruction.

**Décision (29/09) :** différé en V2, comme M4-5. C'est explicitement de la préparation HUD (D16, PRD §10.7 : « préparation HUD ») — or le HUD lui-même est V2 (CLAUDE.md §1). La clé de contexte du PRD (`format|position_group|depth_bucket|phase|street_line`) dépend en partie de `phase`, déjà différé (M4-5), et le PRD ne précise pas quelle granularité matérialiser (agrégat global seul, contexte complet, ou aussi les combinaisons intermédiaires comme « VPIP par position seule ») — un vrai choix produit, pas un détail. Aucun écran V1 ne consomme ces compteurs aujourd'hui. M4-7 (`AnalyticsBackend`) agrège directement depuis `hand_players` sans dépendre de compteurs incrémentaux.

### M4-7 · `AnalyticsBackend` (implémentation SQLite) · M · `DONE` — le 29/09.
API de requête générique : dimensions, mesures (stats/KPIs), filtres → table de résultats.

**CA :**
- Toutes les stats par position × profondeur pour le Hero.
- Performances NFR-P6 (version SQLite) mesurées et consignées.

**Réalisé :**
- Nouveau crate `gr-analytics` (jusqu'ici vide) : trait `AnalyticsBackend::run_report(&ReportRequest) -> Vec<ReportRow>` (PRD §13.5/ADR-002), agnostique du backend (SQLite livré ici, DuckDB en M6 derrière le même trait). `Dimension` (`PositionGroup`, `DepthBucket`), `Measure` (17 stats action/opportunité de PRD §10.2, VPIP à WWSF), `StatCell{opportunities, actions}` (+ `percentage()`, `None` si `opportunities == 0` plutôt qu'un faux `0.0 %`).
- **Portée volontairement limitée** aux 17 stats à couple opportunité/action : AF/AFQ (ratios de compteurs, pas un couple opp/act, cf. `gr_stats::PostflopActionCounts`) et les dimensions phase/format/cartes/jour (aucun écran ne les consomme encore ; phase différée en V2, M4-5) sont hors périmètre.
- `SqliteAnalyticsBackend` agrège directement `hand_players`/`hands` par `SUM`/`GROUP BY` (pas de compteurs incrémentaux : `player_stat_counters` différé en V2, M4-6) — un seul profil Hero à la fois, scopé via `hero_accounts` (même motif que M3-3/M3-4/M3-5).
- **Bug trouvé et corrigé par le test de perf lui-même** : `SUM()` sur un ensemble vide (ou une colonne jamais renseignée) renvoie `NULL` en SQL, pas `0` — `InvalidColumnType` sans `COALESCE(SUM(...), 0)`. Un test de régression dédié (`report_with_no_matching_hands_returns_zero_not_null`) couvre le cas réel correspondant : un profil Hero fraîchement créé, sans aucune main encore importée.
- **Nouvelle migration `0002_hands_hero_player_index.sql`** (`CREATE INDEX ix_hands_hero_player ON hands(hero_player_id)`) — la première vraie migration `0002` du projet (contrairement à M4-3/M4-4 où les colonnes existaient déjà). Justifiée par la mesure : le rapport à 2 dimensions × 10 stats sur 2M mains passait de 7,99 s à 5,6-5,8 s (cible NFR-P6 SQLite : < 8 s), une marge quasi nulle avant l'index jugée trop fragile pour la garder telle quelle.
- Perf (R-PERF, NFR-P6) : jeu de 2M lignes `hand_players` semé directement en SQL (pas via `gr-store::insert_hands`, qui mesurerait le coût de l'import — déjà couvert par M2-3/M2-4/M4-3/M4-4 — pas celui du rapport). **5,6-5,8 s mesurés** (3 lancers), sous la cible de 8 s avec une marge confortable après l'index.
- 4 tests d'intégration (`gr-analytics/tests/report.rs`, mains réellement insérées via `gr-store` donc flags `gr-stats` réels, pas une fixture SQL à la main) + 1 test de perf différé (`--ignored`, `gr-analytics/tests/perf.rs`).

### M4-8 · Validation croisée des stats · S · `DONE` — le 16/12
Si Frédéric a accès à un autre tracker (essai PT4/HM3 ou Xeester), comparer les stats du Hero sur un même échantillon.

**CA :** écarts < 0,5 point, ou différences de définition documentées.

**Réalisé (16/12)** — rapport complet : `docs/validation/M4-8-stats-crosscheck.md`.
- Pas d'autre tracker disponible : contrôle indépendant par `tools/crosscheck_stats.py` (parseur Python séparé, définitions du PRD §10.2), comparaison main par main sur 79 691 mains réelles.
- **Bug trouvé et corrigé** : `gr-stats::preflop` comptait la ligne `collected` comme une décision préflop (fausses opportunités VPIP/PFR/RFI sur les walks, 3-bet et défense de steal après un open non suivi ; écart initial jusqu'à 4,47 points). Correctif + 2 tests ; recalcul unique des mains existantes au démarrage (`recompute_seat_stats_after_m4_8`).
- Après correctif : **écart maximal 0,08 point** ; 9 stats sur 12 identiques main par main. Les désaccords restants (ATS/FSTEAL/RSTEAL) sont tous sur des tables à 4 joueurs (nommage UTG vs CO, voir « Idées / à trier »).

---

## M5 — Résultats MTT et EV all-in (§9, §10.6)

### M5-1 · Calcul des KPIs de résultats · M · `DONE` — le 29/09.
Coût, frais, prize/bounty, tickets (paramètre FACE_VALUE/ZERO), profit, ROI, ROI hors frais, ROI prize pool / bounties, ITM, ABI, freerolls.

**CA :** scénarios chiffrés au centime (fichier `tests/results_scenarios.rs`), y compris re-entry, ticket utilisé et gagné, et PKO.

**Réalisé :**
- `gr-analytics::kpis` — `compute_results_kpis(&[TournamentResult], TicketValuation) -> ResultsKpis`, fonction pure (pas d'I/O, cohérent avec `gr-core`/`gr-stats`) sur des résultats déjà agrégés (`TournamentResult` = 1..N `Bullet` par re-entry). Couvre exactement la liste du BACKLOG : coût, frais, gains prize/bounty/tickets, gains totaux, profit, ROI, ROI hors frais, ROI prize pool/bounties (KO), ITM %, ABI, freerolls.
- **Portée volontairement limitée** à cette liste (pas tout le tableau PRD §9.1) : place moyenne, % de tables finales, meilleur gain, plus gros tournoi et $/heure sont dans le PRD mais pas dans la description BACKLOG de M5-1 — différés à une story dédiée (écran Résultats, M6+). Pas d'intégration `gr-store` non plus (le CA ne demande que les scénarios chiffrés, pas un branchement sur `tournament_entries`/`tournament_bullets` réels) : à faire quand un écran en aura besoin.
- **Simplification documentée** (aucun exemple réel de ticket dans le corpus pour la valider, `docs/formats/winamax.md` §5.2/§7) : ROI prize pool/bounties (KO) se limite aux bullets payés cash — un ticket utilisé ne se décompose pas en part prize/bounty/fee, donc les bullets payés par ticket sont exclus de ces deux ratios spécifiquement (mais comptent normalement dans le coût/profit/ROI global).
- 7 scénarios chiffrés au centime (`gr-analytics/tests/results_scenarios.rs`) : tournoi simple, re-entry (2 bullets d'un même tournoi, ABI divisé par le nombre de tournois pas d'entrées), ticket utilisé (FACE_VALUE vs ZERO), ticket gagné (ITM dépend du statut "ticket gagné", pas de sa valorisation — vérifié explicitement), PKO (bounty seul ≠ ITM, ROI prize pool/bounties calculés séparément), freeroll seul (ROI exclu via `None`, pas un ratio infini) et freeroll mélangé à un tournoi payant.

### M5-2 · Tickets : métadonnées et types · M · `DONE` — le 29/09 (backend uniquement, voir Réalisé).
Table `ticket_types` ; édition « joué via ticket » et « valeur du ticket » par tournoi ; filtre Via ticket.

**Réalisé :**
- `gr-store::ticket_types` — `create_or_update_ticket_type`/`list_ticket_types` (table `ticket_types`, déjà prévue dans `0001_init.sql`, pas de migration) ; `set_tournament_entry_ticket_used`/`set_tournament_entry_ticket_won` éditent les colonnes ticket de `tournament_entries` (déjà prévues elles aussi). Exposé sur `Store` (`create_or_update_ticket_type`, `list_ticket_types`, `set_tournament_entry_ticket_used`, `set_tournament_entry_ticket_won`).
- Écrit pour fonctionner **avant** qu'un summary ne soit attaché (`ON CONFLICT ... DO UPDATE` qui ne touche que ses propres colonnes, jamais `entries_count`/`finish_position`/`prize_cents`/`bounty_cents`) : un `attach_summary` (M2-6) ultérieur ne peut pas écraser une édition manuelle antérieure, et inversement. Testé explicitement (5 tests).
- **Portée volontairement limitée au backend, même raisonnement que les commandes Tauri de M2-5 (Logs) prêtes avant leur consommateur UI :** ni le filtre « Via ticket » (PRD §11, panneau de filtres global qui n'existe pas encore dans l'UI) ni l'écran d'édition (`Tournaments.tsx` est toujours un placeholder depuis M0-5) ne sont câblés. Sans surprise vu l'absence totale d'exemple de ticket dans le corpus (§7, non résolu) : rien à valider côté UI/parsing tant qu'un exemple réel n'existe pas de toute façon.

### M5-3 · Évaluateur de mains et équité · M · `DONE` — le 29/09.
**CA :**
- Valeurs de référence à ±0,1 % en exact.
- HU préflop < 60 ms sur le Celeron (sinon Monte Carlo et justification).
- Multiway en Monte Carlo à graine fixe.

**Réalisé :**
- **Dépendance étudiée avant d'écrire du code** (CLAUDE.md §2.8) : plutôt que réécrire un évaluateur de mains (source classique de bugs subtils sur les égalités/kickers), recherche des crates existants sur crates.io. `rs_poker` (le plus utilisé, 95k+ téléchargements, maintenu activement, Apache-2.0) retenu avec `default-features = false` : ses features par défaut (`arena`, `omaha`, `open-hand-history`) tirent tokio/serde/chrono pour un sous-système CFR/TUI non nécessaire ; en les désactivant, les seules dépendances restantes sont `rand` et `thiserror` (déjà présent ailleurs dans le workspace), aucun appel réseau (le crate alternatif `poker` a une feature optionnelle `static_lookup` qui télécharge une table au build — jamais activée). `rs_poker` reste un détail d'implémentation : `gr-equity` n'expose que des `gr_core::Card` en API publique (`crates/gr-equity/src/convert.rs`), converties par correspondance explicite rang/couleur (les deux crates n'ordonnent pas les couleurs pareil).
- `gr_equity::calculate_equity(&[[Card;2]], &[Card]) -> Result<EquityCalculation, EquityError>` — choisit automatiquement la méthode : énumération exacte pour 2-3 joueurs, Monte Carlo (200 000 tirages, graine fixe) au-delà (PRD §10.6). Fonction pure (pas d'I/O), comme `gr-core`/`gr-stats` ; R-COMP-1 documentée comme responsabilité de l'appelant (M5-4), ce crate ne connaît pas la notion de "main en cours".
- **Recherche de perf substantielle, avec une vraie erreur de mesure corrigée en cours de route** (transparence totale, R-PERF) : la 1ʳᵉ estimation (annoncée à Frédéric avant l'implémentation réelle) était de ~18-20ms pour l'énumération exacte HU preflop, mesurée par erreur *après* l'appel à `.collect()` du générateur de combinaisons — en réalité cette étape à elle seule coûtait ~72-126ms sur la machine de recherche. Cause trouvée : `rs_poker::core::CardIter` s'appuie sur l'instruction matérielle PDEP (BMI2), absente du CPU de la machine de recherche (`is_x86_feature_detected!("bmi2") == false`), donc repliée sur une émulation logicielle lente. Remplacée par un générateur de combinaisons maison à boucles imbriquées (`gr-equity/src/combinations.rs`, indices croissants, indépendant du jeu d'instructions), réparti entre threads par plage d'indices de premier élément (round-robin, pas de double-comptage). Un `#[inline]` manquant sur les deux fonctions les plus chaudes faisait une différence de ~3x (96ms → ~30ms) — trouvé en instrumentant le code phase par phase plutôt qu'en devinant.
- Perf finale (R-PERF) : énumération exacte HU preflop mesurée seule à ~30-50ms sur la machine de recherche (sans BMI2 — probablement pas représentative de la vitesse par cœur du Celeron cible, dans un sens comme dans l'autre ; à confirmer par Frédéric via `just bench` sur la machine réelle). Lancée en même temps que le reste de la suite de tests (qui tourne ses propres threads en parallèle), la contention a fait monter la mesure jusqu'à 84ms — un artefact du harness de test (`#[test]` tourne dans son propre thread, et cette fonction en crée elle-même 4), pas de l'usage réel (un seul calcul d'équité à la fois). Test de perf marqué `#[ignore]` pour éviter un flake CI (même motif que les tests de perf de M4-7/gr-analytics), à lancer seul.
- Valeurs de référence (±0,1 % en exact) : AA vs KK HU preflop calculé à 81,26 % (couleurs totalement disjointes) — la valeur "~81,9%" généralement citée dépend en réalité de la configuration de couleurs choisie (vérifié empiriquement : 82,64 % avec les deux paires partageant leurs deux couleurs). Un test de symétrie parfaite (AKo vs AKo, aucune carte commune) vérifie une égalité exacte 50/50 mathématiquement garantie, indépendante de toute mémoire de référence externe. 14 tests (`gr-equity/tests/equity_scenarios.rs`) : référence exacte, égalité/split, HU preflop, 3 joueurs (conservation de l'équité), Monte Carlo 4-5 joueurs (déterminisme, conservation), validations.
- Multiway Monte Carlo (4+ joueurs) : graine fixe (`0x4772_6170_6869_7465`, jamais destinée à changer — un changement romprait la reproductibilité de calculs déjà affichés), 200 000 tirages (PRD §10.6). Testé déterministe (deux appels identiques → résultat bit-à-bit identique).

### M5-4 · Événements all-in et EV · M · `DONE` — le 29/09.
Calcul post-main, asynchrone, par pot (side pots compris).

**CA :**
- Conservation : Σ EV des joueurs = Σ pots.
- `hand_players.allin_ev_diff_chips` rempli.
- R-COMP-1 respectée (aucun calcul sur une main incomplète).

**Décisions de périmètre validées par Frédéric (29/09), avant implémentation :**
- **Pas de calcul par pot.** Les pots/gagnants sont déjà connus (`HandRecord.pots`, alimenté par les lignes `collected … from main/side pot K` déjà parsées) : pas besoin de reconstruire l'éligibilité aux side pots. L'équité se calcule **une seule fois pour l'ensemble des joueurs impliqués**, contre le pot total (`Σ hand.pots[].amount`) — pas séparément par pot. Limite assumée : sur un all-in multiway à tapis inégaux (vrais side pots), l'équité "pot principal" d'un joueur à tapis court peut différer de son équité "contre tout le monde" ; pour un affichage replayer (pas un solveur), c'est un compromis acceptable. En contrepartie, la conservation Σ EV = Σ pots est garantie par construction (les équités d'un seul calcul somment à 1), sans logique de sommation supplémentaire.
- **Synchrone, pas de file de jobs.** Les évenements all-in sont rares (la plupart des mains n'en ont aucun) et `gr-equity` est déjà rapide (M5-3). R-COMP-1 est satisfaite par construction : le pipeline d'import ne traite que des mains complètes (Winamax n'écrit une main sur disque qu'une fois terminée).

**Réalisé :**
- `gr_equity::detect_all_in_event(&HandRecord) -> Option<AllInEvent>` (nouveau module `gr-equity/src/allin.rs`) : au plus un événement par main (une fois qu'aucune décision supplémentaire n'est possible, la main se conclut automatiquement — pas de second point de décision possible ensuite). Détection purement structurelle à partir de `HandRecord` déjà existant, sans changement du parser : dernière rue avec une décision volontaire enregistrée (hors abattage) < riviere, ET board entièrement distribué (5 cartes) — ce qui ne peut arriver que si les rues restantes ont été distribuées sans action (`docs/formats/winamax.md` §4.4), la signature exacte d'un all-in payé avant la riviere. `None` si un joueur encore en jeu n'a jamais montré ses cartes (PRD : cartes connues requises).
- `allin_ev_diff_chips = gains réels − (équité × pot total)` par joueur impliqué (`gr-store::repo::insert_hand_players`, colonne déjà prévue dans `0001_init.sql`, pas de migration). `detect_all_in_event` appelé une fois par main (pas par siège), comme `assign_positions`/`gr-stats`.
- 6 tests (`gr-equity/tests/allin_events.rs`) : all-in preflop HU (conservation Σ diffs ≈ 0), pas d'évenement sur un showdown normal, pas d'évenement sur un fold non contesté, pas d'évenement si un joueur ne montre jamais ses cartes, pas d'évenement si l'all-in survient sur la riviere elle-même (rien à tirer), all-in à 3 joueurs au turn (conservation). Nouveau test d'intégration `hand_players_get_an_allin_ev_diff_when_the_hand_has_a_real_all_in` sur le corpus réel OBELISK (confirme qu'il contient de vrais all-in, pas seulement que la colonne existe).
- **Régression de perf découverte et corrigée pendant l'implémentation elle-même** (R-PERF) : un test `gr-store` existant important tout le corpus OBELISK (328 mains réelles, dont plusieurs all-in) est passé de <1s à ~16s en debug après ce câblage — `[profile.dev.package."*"]` (ADR-004) ne s'applique **pas** aux membres du workspace (uniquement aux dépendances externes, comportement Cargo documenté mais facile à oublier), donc le code d'énumération exacte de `gr-equity` tournait à `opt-level=0` en `cargo test` normal. Override nommé explicitement ajouté (`[profile.dev.package.gr-equity]`, `opt-level = 2`) : ramène ce test à ~1,7s (×9,5), sans toucher le profil dev du reste du workspace.
- Perf import (R-PERF) : 1168 mains/s sur le corpus synthétique 100k (inchangé par rapport à M4-4) — `gr-synth` ne génère jamais d'all-in (motif "tout se couche sauf la BB"), donc cette mesure ne couvre que le chemin de sortie rapide de `detect_all_in_event`, pas le coût d'un vrai calcul d'équité (déjà mesuré séparément en M5-3).

### M5-5 · Vérification face à Winamax · S · `DONE` — validé par Frédéric le 16/12
**CA :** sur un mois réel, le profit et les frais concordent au centime avec l'historique du compte Winamax (vérification manuelle par Frédéric ; écarts documentés).

---

## M6 — Écrans principaux (§11, §13.1–13.4)

### M6-1 · Panneau de filtres global et presets · M · `DONE (phase 1)` — le 30/09 (§11)
Tous les filtres H4, y compris la grille 13×13 et la saisie texte de ranges ; presets sauvegardés ; état persistant par écran.

**Décision de périmètre validée par Frédéric (30/09), avant implémentation :** le PRD §11 liste 16 dimensions de filtre (profil Hero, dates, room, buy-in, format, ticket, vitesse, taille de table, position, profondeur, phase, grille 13×13, situations préflop, all-in, tags, résultat de main) qui devraient en plus se brancher sur les 4 écrans déjà construits (Accueil, Résultats, Tournois, Mains) — story disproportionnée par rapport aux précédentes. **Phase 1 : dates (presets + plage libre) + profil Hero + presets nommés + état persistant par écran**, branchée sur les 4 écrans. Les 14 autres dimensions restent `TODO` (phase 2 ou V2, à trier — beaucoup nécessitent une capacité backend qui n'existe pas encore : cartes, situations préflop, phase, all-in).

**Réutilisation plutôt que nouveauté :** le filtre "Profil Hero / pseudos" (D19) ne réintroduit rien — il réutilise tel quel le mécanisme `hero_profiles`/`hero_accounts` déjà construit (M3-5) via un sélecteur dans la barre de filtres, qui appelle `set_active_hero_profile_id` déjà existant. Aucun nouveau concept de "profil différent par écran" : c'est un réglage global, comme avant M6-1.

**Persistance :** état de filtre par écran + presets nommés stockés dans `settings` (`Store::get_setting`/`set_setting`, déjà public, même mécanisme que `watched_roots` depuis M3-2) — contenu JSON opaque côté Rust (jamais relu/validé), les types vivent côté TypeScript (`ui/src/lib/filters.ts`). Pas de nouvelle table ni de migration nécessaire.

**Réalisé :**
- `fetch_hero_tournament_results` (M6-2/M6-3) réutilisé tel quel pour Résultats/Tournois (avait déjà `since_ms`/`until_ms`). Deux nouvelles fonctions filtrables ajoutées à `gr_analytics::results` : `fetch_hero_chip_history` (G2) et `fetch_hero_tournament_volume_by_day` (G6), qui ne l'étaient pas encore. `gr_analytics::hands::{count_hero_hands, fetch_hero_hands_page}` (M6-5) gagnent aussi `since_ms`/`until_ms` (littéraux liés directement, même précaution qu'en M6-5 pour ne pas réintroduire un tri complet — revérifié par `perf_hands`, 182 ms à 1M mains après ajout du filtre, toujours largement sous la cible NFR-P7 de 500 ms).
- `src-tauri::home::get_home_snapshot` : la période fixe "30 derniers jours vs 30 jours précédents" (`PERIOD_MS`) est remplacée par `since_ms`/`until_ms` explicites, résolus côté UI. `previous_period` devient `Option<PeriodKpis>` : `None` pour une période non bornée ("tout"), pas de comparaison bien définie dans ce cas. La courbe G1 de l'Accueil reste volontairement **non filtrée** (vue d'ensemble complète, même décision que pour Résultats en M6-2/M6-3 avant que M6-1 n'existe).
- `src-tauri::{results::get_results_snapshot, tournaments::get_tournaments_list, hands::{get_hands_count, get_hands_page}}` gagnent tous `since_ms`/`until_ms`.
- `src-tauri::filters` (nouveau module) — 4 commandes passe-plat vers `settings` (`get_filter_state`/`set_filter_state` par écran, `get_filter_presets`/`set_filter_presets`).
- `ui/src/lib/filters.ts` — store Zustand (première vraie utilisation du package, présent depuis M0-2 mais jamais utilisé jusqu'ici), `resolveDateRange` (presets → bornes concrètes, horloge locale car le backend ne connaît que l'UTC, R-MONEY), hydratation depuis `settings` au montage.
- `FilterBar.tsx` (nouveau), rendu dans l'en-tête partagé de `AppShell` (placeholder vide depuis M0-5) : sélecteur de profil Hero (visible seulement si plusieurs profils existent), boutons de preset de date + plage libre, application/sauvegarde de presets nommés — visible uniquement sur les 4 écrans branchés (pas sur le détail d'un tournoi ni les écrans sans données filtrables).
- **Piège de purity React Compiler trouvé et corrigé avant merge** : `Date.now()` appelé directement dans le corps de rendu (pour résoudre le preset et calculer la clé de requête) est rejeté par la règle ESLint `react-hooks/purity` ("Cannot call impure function during render"). Corrigé en utilisant l'objet `DateRangeState` (le preset choisi, pas les bornes résolues) comme clé de requête TanStack Query, et en ne résolvant les bornes concrètes (`resolveDateRange(range, Date.now())`) qu'à l'intérieur de `queryFn`, jamais pendant le rendu — même principe que `AppShell.tsx` le faisait déjà pour `startOfTodayMs()`.
- Home/Results/Tournaments/Hands mis à jour pour lire leur propre plage depuis le store et la passer aux commandes IPC.
- **CA (comportement visuel du panneau, persistance entre sessions)** à valider par Frédéric via `just dev` : test d'usage humain, pas vérifiable automatiquement depuis cet environnement.

### M6-2 · Accueil / KPIs · M · `DONE` — le 29/09.
**CA :** < 1 s à 1 M mains (NFR-P5) ; variations par rapport à la période précédente.

**Décision de périmètre validée par Frédéric (29/09), avant implémentation :** cartes KPI (valeur + variation vs période précédente, **sans** sparkline) + graphe G1 en format réduit (premier usage réel d'ECharts) + « dernière session » + « état de l'import ». Différés faute d'infrastructure : sparklines (nécessitent un historique de KPI par période, pas encore stocké/conçu) et « top 3 leaks » (nécessite le moteur de benchmarks/leaks, M7-2, pas encore construit).

**Réalisé :**
- `gr-analytics::home` (nouveau module) — `fetch_hero_tournament_results` (jointure `tournament_entries`×`tournament_bullets`, un `TournamentResult`/`Bullet` par tournoi réutilisant directement `compute_results_kpis`, M5-1) et `hero_allin_ev_diff_bb` (somme de `hand_players.allin_ev_diff_chips` en bb, M5-4), toutes deux filtrées `[since_ms, until_ms)`. **Bug trouvé et corrigé par les tests avant merge** : le ticket gagné (`tournament_entries.ticket_won_type_id`, colonne au niveau de l'entrée, pas du bullet) s'appliquait à *tous* les bullets d'une re-entry au lieu du dernier seul, faute d'effacer l'affectation précédente à chaque nouvelle ligne — un test dédié (re-entry + ticket utilisé + ticket gagné, valeurs chiffrées) l'a fait échouer immédiatement.
- `gr-store::sessions` gagne `latest_session` (dernière session + tournois qu'elle a touchés, via `hands.session_id`) et `total_session_ms_in_range` (durée totale de session par période, pour le KPI "$/h" — une session est comptée entièrement dans la période où elle a commencé, pas répartie au prorata si elle la chevauche, approximation documentée dans le même esprit que M5-4). `gr-store::status` gagne `count_all_hands` (mains importées, tous profils confondus — indicateur de santé globale de l'import, pas scopé Hero).
- `src-tauri::home::get_home_snapshot` orchestre les deux crates (direction de dépendance respectée, CLAUDE.md §5) : périodes courante/précédente (30 derniers jours vs les 30 jours précédents — aucun panneau de filtres/dates réglable tant que M6-1 n'existe pas, valeur par défaut assumée), courbe de profit cumulé (G1, tout l'historique, non filtrée par période) avec et sans bounties (réutilise `compute_results_kpis` avec les bounties mises à zéro plutôt que de dupliquer la logique de coût), meilleur/pire tournoi de la dernière session. 3 tests unitaires sur les fonctions pures (cumul chronologique, exclusion des tournois sans `started_at` connu, sélection meilleur/pire).
- Écran `Home.tsx` : 8 cartes KPI (Profit, ROI, ITM, ABI, Tournois, Frais payés, Écart EV all-in en bb, $/h), signe visible via `Intl.NumberFormat({signDisplay:'exceptZero'})` plutôt que la couleur seule (D15, mode monochrome par défaut) ; `ProfitCurveChart` (ECharts, courbe G1) ; cartes « Dernière session »/« État de l'import ». Nouveau `ui/src/lib/format.ts` (formatage centimes/pourcentage/bb/durée, réutilisable par les futurs écrans M6). `echarts` importé **dynamiquement** (`import('echarts')` dans l'effet de montage, pas en tête de fichier) après avoir observé que l'import statique alourdissait le chunk de la route Accueil à >1 Mo et faisait échouer `AppShell.test.tsx` par timeout (le rendu du graphe ne se déclenche que si des tournois existent, donc `echarts` n'est plus du tout chargé dans ce test) — chunk `routes-*.js` revenu de 1,12 Mo à 7,2 Ko après correction.
- **Perf (NFR-P5), avec une vraie marge insuffisante trouvée et corrigée avant merge** : `crates/gr-analytics/tests/perf_home.rs` (`#[ignore]`, sème 1M mains + 5000 tournois) mesure `fetch_hero_tournament_results` + `hero_allin_ev_diff_bb` + `total_session_ms_in_range` (périodes courante et précédente) + la courbe G1 non filtrée. 1ʳᵉ mesure : **969 ms** — sous la cible d'1 s mais avec une marge de ~3 % seulement, jugée trop fragile pour la machine cible réelle (Celeron N5095A, plus faible que la machine de recherche, CLAUDE.md §4). Décomposition par requête : `hero_allin_ev_diff_bb` à elle seule coûtait ~470-480 ms par appel (×2), les deux requêtes tournoi restant sous 15 ms. Cause : l'index existant `ix_hp_hero (is_hero, player_id)` scanne *toutes* les mains d'Hero (1M lignes) alors que les événements all-in sont rares (M5-4). **Nouvelle migration `0003_hand_players_hero_allin_index.sql`** — index partiel `ix_hp_hero_allin ON hand_players(hand_id) WHERE is_hero = 1 AND allin_ev_diff_chips IS NOT NULL` — mais SQLite ne le choisissait pas spontanément sans statistiques `ANALYZE` (vérifié via `EXPLAIN QUERY PLAN` sur un binaire de diagnostic jetable) ; forcé explicitement via `INDEXED BY ix_hp_hero_allin` dans `hero_allin_ev_diff_bb`. Mesure finale (2 runs) : **717 ms et 725 ms**, marge ramenée à ~28 %.

### M6-3 · Résultats : graphes G1 à G6 + pivot · M · `DONE` — phase 1 le 29/09, phase 2 le 30/09 (§9.2, §13.2)
**CA :**
- G2 superpose le réel et l'EV.
- Échantillonnage LTTB au-delà de 5 000 points.
- Export CSV du pivot.

**Décision de périmètre validée par Frédéric (29/09), avant implémentation — « Phase 1 » :** G1 (repris de M6-2) + G2 (réel vs EV all-in) + G6 (volume, version « par jour ») + pivot réduit (buy-in × KO/non-KO, avec les KPI §9.1 déjà calculés) + export CSV. Différés à une phase 2 dédiée :
- **G3** (ROI par buy-in) et **G5** (distribution des places) : pas de blocage technique, juste hors du premier lot.
- **G4** (ROI par format complet KO/PKO/Mystery/Space) : bloqué par une limite déjà documentée depuis M2-6 — le summary Winamax ne permet de fiabiliser que « bounty ou pas », pas le sous-type précis.
- **Pivot complet** (dimensions vitesse/jour de semaine/heure/mois) et les KPI §9.1 qui lui manquent encore (place moyenne, % tables finales, meilleur gain, plus gros tournoi) : pas encore calculés.

**Phase 2 (30/09), à la suite de M6-2 dans l'ordre choisi par Frédéric (phase 2 avant M6-4/M6-5, elles-mêmes avant M6-1) :** G3, G5, le pivot complet (vitesse/jour de semaine/heure/mois) et les 4 KPI §9.1 restants (place moyenne, % tables finales, meilleur gain, plus gros tournoi), exactement le périmètre laissé en attente par la phase 1 ci-dessus — pas de nouvelle négociation de périmètre nécessaire, celle de la phase 1 couvrait déjà ce lot.
- **Nouveau blocage découvert pendant cette phase, même catégorie que G4** : la mise en évidence de « la bulle » (PRD §9.2, sortie juste avant les places payées) sur G5 demanderait `tournaments.paid_places`, colonne du schéma jamais renseignée. Vérification faite dans `docs/formats/winamax.md` §5.2 (ligne « ❓ places payées | absentes des blocs | ✅ absence ») : le nombre de places payées est confirmé **absent** du format de summary Winamax, pas seulement non-observé. G5 est donc livré sans la mise en évidence de la bulle — distribution de percentile de sortie seule, comme G4 c'est une limite du format source, pas un report.
- `TournamentResultRow` (`gr-analytics::home`) gagne `speed`/`entrants`/`finish_position` (déjà en base depuis M2-6, jamais exposés jusqu'ici) et `weekday_utc`/`hour_utc`/`month_utc` : ces 3 derniers sont calculés côté SQL (`strftime('%w'|'%H'|'%m', t.started_at/1000, 'unixepoch')`) plutôt qu'en Rust — SQLite connaît déjà le calendrier grégorien correct (mois de longueur variable, années bissextiles), pas besoin d'ajouter `chrono` pour ce seul besoin ni de réimplémenter l'algorithme à la main. Vérifié par un test d'intégration sur epoch 0 (jeudi 1ᵉʳ janvier 1970 UTC, fait connu) contre un vrai `Store`, pas seulement des valeurs de confiance.
- `gr_analytics::results` gagne `roi_by_buyin` (G3, mêmes tranches que le pivot phase 1 mais sans le croisement KO), `finish_percentile_distribution` (G5, `finish_position / entrants` bucketé par dizaine, tournois `PROVISIONAL` sans summary exclus), `compute_additional_kpis` (les 4 KPI §9.1 restants — place moyenne, % tables finales avec un seuil fixe de 9 sièges faute d'écran de paramètres, meilleur gain, plus gros tournoi par nombre d'inscrits) et 4 nouvelles dimensions de pivot (`pivot_by_speed`, `pivot_by_day_of_week`, `pivot_by_hour`, `pivot_by_month`), chacune avec son export CSV. Le pivot buy-in × KO/non-KO de la phase 1 n'a pas été généralisé (pas de refactoring hors story) : les nouvelles dimensions vivent à côté, en dupliquant sciemment le petit gabarit regroupement + CSV plutôt que d'introduire un type générique qui aurait touché du code déjà testé.
- Écran `Results.tsx` : sélecteur de dimension (5 boutons) pour le pivot, un seul tableau générique de rendu ; nouveaux `RoiByBuyinChart` (G3, barres ROI %) et `FinishDistributionChart` (G5, barres par tranche de percentile) ; 4 cartes KPI supplémentaires.
- Perf : `fetch_hero_tournament_results` a gagné 6 colonnes SQL (3 `strftime` en plus des 3 déjà prévues) sans repasser sous la marge du NFR-P5 de M6-2 — reesuré avec `perf_home` (`--release --ignored`) : 651 ms sur 1M mains (vs 717-725 ms avant cette phase), toujours sous la cible d'1 s.

**Prérequis découvert et comblé avant de commencer G2 (décision validée avec Frédéric, 29/09) :** `hand_players.net_chips`/`net_bb` existent depuis `0001_init.sql` (M2-1) mais n'avaient jamais été calculés — reporté « à M4 » par la note de M2-2, jamais repris par aucune story M4. G2 (« cumul des jetons gagnés... par main ») en avait besoin de façon bloquante.
- `gr_stats::compute_net_chips`/`compute_net_bb` (nouveau module `gr-stats/src/chips.rs`) : identité comptable `gains (hand.pots[].winners) − mises (hand.actions)`, réutilisable sans reconstruire les mises street par street — le parser normalise déjà `raises X to Y` en un `amount` incrémental (`gr-parser-winamax::parse_action_line`), donc une simple somme des montants d'action suffit. 7 tests, dont une propriété de conservation (Σ net_chips = −rake) vérifiée sur les 328 vraies mains du corpus OBELISK, pas seulement des mains construites à la main.
- Câblé dans `gr-store::repo::insert_hand_players` (colonnes déjà prévues, aucune migration). **Rétro-remplissage** pour les mains déjà importées : `gr-store::backfill_net_chips` relit `hand_raw` (seule source du détail des pots gagnants — `PotResult` ne vit qu'en mémoire pendant le parsing, jamais persisté ailleurs) et reparse (Winamax uniquement). Lancé dans un thread séparé au démarrage de `src-tauri` (pas dans `.setup()`, qui bloquerait le lancement de l'app le temps de reparser tout un corpus existant) ; sans effet (quasi instantané) une fois le rattrapage initial fait.

**Réalisé :**
- `gr-analytics::results` (nouveau module) — `fetch_hero_chip_history` (historique par main, réel + ajusté EV all-in via `hand_players.allin_ev_diff_chips`, M5-4), `fetch_hero_tournament_volume_by_day` (groupé par jour calendaire UTC, basé sur `hands`/`tournaments` — pas `tournament_entries`, qui n'existe qu'une fois le summary attaché), `pivot_by_buyin_and_ko` + `pivot_to_csv` (fonctions pures, réutilisent `compute_results_kpis` de M5-1 sans dupliquer sa logique de coût/ticket).
- `gr_analytics::lttb` (nouveau module) — Largest-Triangle-Three-Buckets écrit à la main (aucun crate LTTB dans l'écosystème testé/disponible) : garde toujours le premier/dernier point, teste par une main construite exprès (un pic isolé dans une série plate doit survivre à l'échantillonnage — contrairement à un sous-échantillonnage uniforme). Pour les graphes à deux séries superposées (G1 avec/sans bounties, G2 réel/EV), LTTB tourne sur des **indices** (pas les abscisses réelles) pour choisir quelles lignes garder, puis les deux séries sont relues aux mêmes indices — sinon, exécuté séparément par série, LTTB choisirait des points différents et casserait la superposition.
- `src-tauri::results::get_results_snapshot` — assemble les quatre morceaux, applique le downsampling LTTB (>5000 points) à G1 et G2.
- Écran `Results.tsx` : réutilise `ProfitCurveChart` (M6-2) pour G1 ; nouveaux `ChipCurveChart` (G2, ECharts, mêmes conventions que G1 — import dynamique, couleurs via tokens CSS) et `VolumeChart` (G6, barres) ; tableau du pivot ; bouton d'export CSV (téléchargement navigateur via Blob, pas de nouvelle dépendance Tauri).

### M6-4 · Tournois : liste et détail · M · `DONE (phase 1)` — le 30/09 (§13.3)
Détail : évolution du tapis, all-in, mains, adversaires avec badge de classification (après M7-5), édition des métadonnées.

**Décision de périmètre validée par Frédéric (30/09), avant implémentation :** Phase 1 = liste virtualisée + détail d'un tournoi, **en lecture seule**. Différé, cette fois **entièrement à la V2** (pas une phase 2 rapprochée comme M6-2/M6-3) :
- **Édition des métadonnées** (via ticket, vitesse, valeur du ticket gagné) — la partie ticket a son backend prêt depuis M5-2 (jamais câblé), mais l'ajout d'une correction manuelle de vitesse toucherait aussi `attach_summary` (protéger une édition manuelle d'un futur re-rattachement de summary), jugé trop risqué pour être fait rapidement à la suite.
- Le badge de classification des adversaires (UC10) reste différé après M7-5 (moteur de classification pas encore construit), comme déjà noté avant cette story.

**Nouvelle dépendance ajoutée, confirmée avec Frédéric avant implémentation (CLAUDE.md §2.8) :** `@tanstack/react-virtual` (même famille que `@tanstack/react-table` déjà utilisé) — CLAUDE.md §6 impose un tableau virtualisé au-delà de 200 lignes, et le corpus réel de Frédéric compte des milliers de tournois.

**Réalisé :**
- `gr-analytics::home::fetch_hero_tournament_results` (M6-2/M6-3) gagne un 5ᵉ paramètre `tournament_id: Option<i64>` (filtre optionnel sur un seul tournoi, `None` = tous — réutilisé tel quel pour l'en-tête du détail, pas de requête dupliquée) ainsi que `status`/`total_played_seconds` sur `TournamentResultRow` (2 colonnes SQL de plus, `t.status` et somme de `tournament_bullets.played_seconds`).
- `gr-analytics::tournaments` (nouveau module) — `fetch_hero_tournament_aggregates` (mains jouées + écart EV all-in cumulé en bb, groupés par tournoi, un seul passage sur `hand_players`/`hands`) ; `fetch_tournament_hero_hands` (tapis en début de main via `hand_players.start_stack`/`stack_bb`, déjà calculés à l'import — pas de reconstruction depuis `net_chips` comme G2 a dû le faire faute d'alternative) ; `fetch_tournament_opponents` (adversaires distincts rencontrés, sans badge de classification).
- `src-tauri::tournaments::{get_tournaments_list, get_tournament_detail}` — assemblent les morceaux ci-dessus ; les KPI par tournoi (coût/gains/profit/tickets) réutilisent directement `compute_results_kpis` (M5-1) sur un slice d'un seul élément, sans nouvelle logique de calcul.
- Écran `Tournaments.tsx` : tableau virtualisé (`@tanstack/react-virtual`, grille CSS plutôt qu'un `<table>` HTML — incompatible avec le positionnement `absolute` des lignes virtualisées), toutes les colonnes PRD §13.3, clic sur une ligne → détail. Écran `TournamentDetail.tsx` (nouvelle route `/tournaments/$tournamentId`) : en-tête (buy-in, place, gains, profit), `TournamentStackChart` (nouveau, ECharts, mêmes conventions que G1/G2 — import dynamique), tableau des all-in, tableau des adversaires, liste des mains (non virtualisée : une seule tournoi tient toujours en quelques dizaines/centaines de mains, pas besoin).
- **CA (comportement visuel du tableau virtualisé, navigation liste→détail)** à valider par Frédéric via `just dev` : test d'usage humain sur une vraie fenêtre Tauri, pas vérifiable automatiquement depuis cet environnement (même limite que M3-1/M3-3).

### M6-5 · Mains : liste virtualisée · M · `DONE` — le 30/09 (§13.4)
**CA :**
- Premier affichage < 500 ms avec 1 M mains en base.
- Tag en masse.
- Double-clic → Replayer (placeholder avant M7-3).

**Décision de périmètre :** contrairement à M6-2/M6-3/M6-4, aucune négociation de périmètre nécessaire ici — les 3 CA ci-dessus couvraient déjà exactement ce qui a été livré. Les 9 tags prédéfinis (PRD §13.7/D27 : « Bad beat, Cooler, Hero call, Bluff, Erreur préflop, Erreur postflop, À revoir, Spot ICM, Question coach ») sont déjà entièrement spécifiés par le PRD (pas une donnée à inventer, R-FORMAT ne s'applique pas ici) : semés directement plutôt que d'attendre M7-4. **Tags libres, note texte par main et filtre par tag restent le périmètre de M7-4** (Tags et notes) — non touchés ici.

**Nouvelle dépendance :** aucune (`@tanstack/react-virtual`, ajoutée pour M6-4, est réutilisée).

**Architecture — pagination côté backend (différent de M6-2/M6-3/M6-4) :** contrairement aux écrans précédents (quelques milliers de tournois, tout l'historique tient en mémoire), le volume de mains vise 1 M+ (NFR-P7). Le frontend ne charge donc que les pages visibles du tableau virtualisé (`@tanstack/react-query` `useQueries`, une requête par page de 100 lignes, mise en cache), pas un instantané complet.

**Perf (NFR-P7), avec un vrai problème d'index trouvé et corrigé avant merge, en 3 temps :**
1. 1ʳᵉ mesure (requête telle qu'écrite au départ, avec un `LEFT JOIN`/`GROUP_CONCAT` des tags avant la `LIMIT`) : **4,6 s** à 1M mains — le `GROUP BY` sur l'ensemble filtré forçait SQLite à tout matérialiser et trier avant de ne garder que la page. Corrigé en sortant les tags de la requête paginée (page d'abord, tags de cette seule page ensuite, 2ᵉ requête ciblée sur au plus 100 `hand_id`).
2. 2ᵉ mesure (nouvel index composé `ix_hands_hero_player_played_at (hero_player_id, played_at DESC)`, migration `0005`, forcé via `INDEXED BY` comme en M6-2) : toujours **2,4 s**. Diagnostiqué via `EXPLAIN QUERY PLAN` (déjà la méthode de M6-2) : `USE TEMP B-TREE FOR ORDER BY` restait présent malgré l'index composé et malgré `INDEXED BY`.
3. **Cause racine trouvée** : le filtre `hero_player_id IN (SELECT player_id FROM hero_accounts WHERE profile_id = ?1)` est une sous-requête — SQLite ne peut pas prouver à la compilation qu'elle ne renverra qu'une seule valeur, donc il ne peut pas garantir que le résultat reste déjà trié par l'index et rajoute systématiquement un tri complet. Fixé en résolvant les `player_id` du profil **côté Rust d'abord** (`resolve_hero_player_ids`), puis en liant des entiers littéraux : SQLite reconnaît alors le cas courant (un seul pseudo Hero) comme une simple égalité et n'a plus besoin de trier. Mesure finale : **85,6 ms** (page : 1,1 ms, `COUNT` : 84 ms — inévitable, doit visiter les ~1M entrées d'index correspondantes), marge ~83 % sur la cible de 500 ms. Cette limite (sous-requête empêchant l'exploitation de l'ordre d'un index) n'était pas apparue en M6-2/M6-3 : leurs requêtes filtraient par plage de dates ou par tournoi, jamais par un ensemble de `player_id` potentiellement multi-valeurs.
- Cas multi-pseudos (plusieurs `hero_accounts` pour un même profil, rare) : reste sur le chemin `IN (littéraux multiples)`, donc un tri reste possible — limite acceptée et documentée dans le code, pas mesurée spécifiquement (cas non prioritaire).

**Réalisé :**
- `gr_analytics::hands` (nouveau module) — `count_hero_hands`, `fetch_hero_hands_page` (colonnes déjà calculées à l'import : position, `eff_stack_bb`, `preflop_line`, `net_bb`, écart EV all-in en bb — aucun nouveau calcul).
- `gr-store::tags` (nouveau module) — `list_tags`, `tag_hands` (application en masse, idempotente par `INSERT OR IGNORE` sur `(hand_id, tag_id)`). **Nouvelle migration `0004_predefined_tags.sql`** (seed des 9 tags, `label_key` = clé i18n) et **`0005_hands_hero_player_played_at_index.sql`** (index de perf ci-dessus).
- `src-tauri::hands::{get_hands_count, get_hands_page, list_tags, tag_hands}` — `get_hands_count` séparée de `get_hands_page` pour ne pas repayer le `COUNT` (~84 ms) à chaque page demandée pendant le défilement.
- Écran `Hands.tsx` : tableau virtualisé (grille CSS, mêmes conventions que M6-4), pages chargées à la demande selon la plage visible du virtualizer (`useQueries`), sélection multiple (cases à cocher) + barre d'action « tag en masse » (les 9 tags prédéfinis), double-clic → `/replayer` (placeholder).
- **CA de perf et comportement visuel** à valider par Frédéric via `just dev` (fenêtre Tauri réelle) : la mesure automatisée ci-dessus couvre la requête, pas le rendu React lui-même.

---

## M7 — Analyse (§12, §13.5–13.8, §14)

**Décisions de périmètre pour tout le jalon, validées par Frédéric (30/09) avant de commencer :** M7-2, M7-4 et M7-5 sont reportées en V2 ; M7-1 est réduite aux rapports prédéfinis (pas le constructeur générique) ; M7-3, M7-6, M7-7 gardent leur périmètre PRD tel quel.

### M7-1 · Constructeur de rapports · M · `DONE (phase 1)` — le 30/09 (§13.5)
1 à 2 dimensions × N mesures, filtres, tri, mise en forme par rapport aux benchmarks, sauvegarde, et les 5 rapports prédéfinis.

**Décision de périmètre (30/09) :** **uniquement les rapports prédéfinis** — pas le constructeur générique (choix libre de dimensions/mesures, filtres, tri, sauvegarde/duplication/renommage), différé. Des 5 rapports prédéfinis du PRD §13.5, seuls 4 sont construits maintenant : « Préflop par position », « Défense de BB par profondeur », « Open-shove par profondeur × position », « Postflop (c-bet) ». **« Résultats par phase » est bloqué** : il a besoin de la phase du tournoi (`hands.phase_by_level`/`phase_by_players`), et M4-5 (qui les calcule) a déjà été reportée en V2 le 29/09 — ce rapport la rejoint en V2 plutôt que d'afficher un unique groupe « phase inconnue » sans intérêt fonctionnel.

**Réalisé :**
- 3 des 4 rapports réutilisent directement `AnalyticsBackend::run_report` (M4-7, déjà construit et testé) : « Préflop par position » (dimension `PositionGroup`, 9 mesures préflop), « Open-shove par profondeur × position » (dimensions `DepthBucket`×`PositionGroup`, mesure OSHOVE), « Postflop (c-bet) » (dimension `PositionGroup`, mesures CBF/CBT/FCBF) — aucune nouvelle requête, juste la bonne combinaison dimension(s)/mesures.
- « Défense de BB par profondeur » (PRD §12.2 : « Fold BB to steal ») a besoin d'une requête dédiée (nouveau `gr_analytics::fetch_bb_defense_by_depth`) : filtre sur la position brute `BB` (`hand_players.position`), pas le groupe `"Blinds"` qui fusionne SB et BB (PRD §10.4) — la `AnalyticsBackend` générique ne fait pas de filtre (portée de M4-7).
- `src-tauri::reports` (nouveau module) — 4 commandes dédiées (pas un dispatcher générique par id de rapport), chacune scoping au profil Hero actif.
- Écran `Reports.tsx` : 4 boutons de sélection, un tableau générique pour les 4 formes de rapport (1 ou 2 dimensions, N mesures), valeurs sous le seuil d'échantillon (30 par défaut, PRD §10.1, pas d'écran de paramètres pour le régler) grisées plutôt que masquées.
- Pas de filtre de période (M6-1) pour l'instant : `FilterBar` ne reconnaît pas encore l'écran Rapports — à étendre si besoin dans une story dédiée plutôt que d'élargir M7-1.

### M7-2 · Leaks et benchmarks · M · `BLOCKED(différé en V2, décision Frédéric le 30/09)` (§12)
Table `benchmarks` + valeurs par défaut §12.2 ; matrice stat × profondeur ; Top 10 pondéré ; clic → mains filtrées ; import/export JSON.

### M7-3 · Replayer · M · `DONE` — le 30/09 (§13.7)
Table monochrome, contrôles, raccourcis, historique brut surligné, pots/SPR, équité et EV aux all-in.

**CA :** rejoue correctement 100 % des mains du corpus (test de bout en bout : état final du replayer = résultat parsé). ✅ `every_action_of_the_real_corpus_finds_a_raw_line` (`gr-store`) rejoue chaque main de `fixtures/winamax/**/*_real_holdem_no-limit.txt` et vérifie que chaque action trouve sa ligne brute.

**Réalisé :**
- `gr-store::replay` (nouveau module) — reparse `hand_raw` (même motif `backfill::backfill_net_chips`) puis reconstruit un `ReplayStep` par action (tapis/pot/cartes visibles/board juste après l'action). Pot affiché = pot unique cumulé (Σ contributions − Σ collectes), pas un découpage main pot/side pots pendant le jeu — même simplification documentée que `gr_equity::allin` (side pots réels visibles au moment de leur collecte et dans `final_pots`). SPR = tapis de l'acteur (pas le "tapis effectif" plafonné par le plus gros adversaire, différent de `gr_stats::depth`), documenté dans le code.
- **Correspondance ligne brute** : chaque action associée à sa ligne 0-indexée dans le texte brut via un marcheur séquentiel (pseudo entier inclus dans le préfixe recherché, jamais ambigu même sur un pseudo contenant un mot d'action, cf. fixture `edge-cases/pseudo-contains-action-verb`).
- `gr-equity::allin` étendu avec `compute_all_in_details`/`AllInDetails`/`AllInPlayerDetail` (équité + EV par joueur, pas seulement l'écart) — `detect_all_in_event` réécrit par-dessus pour préserver exactement son comportement existant (callers `gr-store::repo`/`gr-ingest::import` inchangés).
- Navigation main précédente/suivante : simplification documentée — chronologique simple sur `hands.hero_player_id`, pas la liste filtrée d'origine (aucun contexte de filtre courant transmis par le routing actuellement).
- `src-tauri::replayer::get_hand_replay` — une seule commande (pas de scope par profil Hero actif, le `hand_id` suffit).
- Écran `Replayer.tsx` (route `/replayer/$handId`) : table ovale monochrome (disposition trigonométrique CSS, `ReplayerTable.tsx`, aucune dépendance graphique), contrôles début/précédent/lecture-pause/suivant/fin + vitesse 0,5×–4×, raccourcis clavier ←/→/espace, panneau historique brut avec ligne courante surlignée (auto-scroll), panneau équité/EV à l'all-in (révélé une fois la rue de l'all-in atteinte en lecture), pots finaux, SPR/mise en % du pot par décision, tags (réutilise l'API M6-5). `Hands.tsx` : double-clic navigue désormais vers `/replayer/$handId` avec le vrai `hand_id` (route `/replayer` sans id redirige vers Mains).

**Bug trouvé via `just dev` et corrigé avant merge (30/09) :** `routes/replayer.$handId.tsx` est imbriquée sous `routes/replayer.tsx` par la convention TanStack Router (même préfixe de nom de fichier — même mécanisme que `tournaments.$tournamentId.tsx`/`tournaments.tsx`, M6-4, potentiellement affecté par le même bug, pas vérifié). Sans `<Outlet />` dans le composant parent, le routeur ne rend jamais l'enfant même quand son URL matche : le double-clic naviguait bien vers `/replayer/$handId` mais affichait toujours l'état "aucune main sélectionnée" de la route parente. Corrigé en convertissant `replayer.tsx` en route de layout (`ReplayerLayout`, ne rend que `<Outlet />`) et en déplaçant l'état "aucune main sélectionnée" vers une nouvelle route index `replayer.index.tsx`.

### M7-4 · Tags et notes · M · `BLOCKED(différé en V2, décision Frédéric le 30/09)` (D27)
9 tags prédéfinis + tags libres + note par main ; filtre par tag.

**Note :** les 9 tags prédéfinis et l'application en masse depuis l'écran Mains sont déjà livrés (M6-5, 30/09) — seuls les tags libres, la note texte par main et le filtre par tag (dans le panneau de filtres global, M6-1) restent différés ici.

### M7-5 · Classification des joueurs · M · `BLOCKED(différé en V2, décision Frédéric le 30/09)` (§14)
Moteur de règles (JSON), éditeur avec prévisualisation, recalcul en fond, badges dans le Replayer et dans le détail d'un tournoi ; notes et label couleur par joueur.

### M7-6 · Backend DuckDB · S · `DONE` — le 30/09 (ADR-002)
Feature `analytics-duckdb`, synchronisation incrémentale par curseur, bouton « Reconstruire ».

**CA :**
- ✅ Mêmes résultats que le backend SQLite (tests d'équivalence) : `crates/gr-analytics/tests/duckdb_equivalence.rs`, 4 tests (1 dimension, 2 dimensions × 17 mesures, agrégat sans dimension, reconstruction), sur de vraies mains insérées via `gr-store`.
- ✅ Gain ≥ ×3 sur NFR-P6 à 2 M mains — **mesuré : ×44,3** (SQLite 5,39 s, DuckDB 122 ms ; SQLite lui-même sous sa propre cible < 8 s). `cargo test -p gr-analytics --release --features analytics-duckdb -- --ignored --nocapture perf_duckdb`. Gain largement au-dessus du seuil : pas de rapport de benchmark/ADR nécessaire (la CA ne l'exige qu'en cas d'échec de la porte ×3).

**Décision de périmètre (validée par Frédéric, 30/09) :** `DuckDbAnalyticsBackend` implémente uniquement le trait générique `AnalyticsBackend` (les 4 rapports prédéfinis de l'écran Rapports, M7-1) — c'est tout ce que ce trait sert aujourd'hui. Étendre DuckDB aux pivots/KPIs de Résultats et Accueil (requêtes SQL dédiées, jamais passées par ce trait) est **différé en V2** (`docs/V2.md`).

**Réalisé :**
- `gr-analytics::duckdb_backend` (nouveau module, `#[cfg(feature = "analytics-duckdb")]`) — `open`/`sync_incremental`/`rebuild`/`DuckDbAnalyticsBackend`. Deux tables dénormalisées **hero-only** (`f_hand_player`, `hero_accounts` — simplification documentée : c'est tout ce que `SqliteAnalyticsBackend` lit déjà) synchronisées par curseur `hands.id` (`sync_state`, persisté dans `analytics.duckdb` lui-même, pas dans `gr-store::settings` — le fichier n'est jamais sauvegardé donc le curseur repart naturellement à zéro s'il est supprimé). Résolution `hero_player_id -> profile_id` à la requête (pas au sync, via `hero_accounts` resynchronisée en entier à chaque fois) pour éviter qu'un rattachement de pseudo après le sync ne rende le cache silencieusement faux.
- `src-tauri::analytics_duckdb` (nouveau module, compile toujours) — thread dédié, seul propriétaire de la `duckdb::Connection` (`Send`, pas besoin de `Mutex`/`Sync`), reçoit les demandes par canal `mpsc` : notification (débounce 5 s, PRD §7.3 point 8, coalescée) ou reconstruction (immédiate, bloque sur une réponse). Déclencheurs : fin d'import manuel (`import::import_paths`) et watcher temps réel (`watch.rs`, tick `hands://new`). Commande `reconstruct_analytics_index` toujours enregistrée — renvoie une erreur explicite (pas un branchement conditionnel côté frontend) si le build n'a pas la feature ou si l'ouverture a échoué au démarrage.
- Section « Analytique » minimale dans l'écran Paramètres (bouton « Reconstruire l'index analytique ») — ajout autonome en attendant la refonte complète M8-1, décision validée par Frédéric.
- Nouvelle dépendance `duckdb` (crate, feature `bundled`) : déjà nommée par le PRD (§7.3/ADR-002), pas une dépendance à reconfirmer. Coût de compilation réel et notable (C++ vendoré) confirmé en pratique (~35-40 min la première fois, `cargo build`/`cargo clippy` ont des caches de compilation séparés donc chacun recompile une fois) — déjà anticipé par ADR-004 (`just dev` sans la feature, `just dev-full` avec).

### M7-7 · Grille 13×13 des mains de départ · S · `DONE` — le 30/09 (§13.5)

**Vérifié avant de commencer (30/09, demande de Frédéric) :** rien n'existe encore — ni composant UI, ni donnée backend. `hand_players.hand_class` (ex. `'AKs'`, `'TT'`, `'Q9o'`) est une colonne prévue depuis `0001_init.sql` (M2-1) mais **jamais calculée**, même situation que `net_chips` avant sa découverte en M6-3. Une vraie story à construire de zéro (calcul de `hand_class` depuis `hole_cards` + rétro-remplissage des mains déjà importées, puis la grille elle-même), pas une simple UI à brancher sur une donnée existante.

**Réalisé :**
- `gr_stats::compute_hand_class(a, b)` (nouveau, `crates/gr-stats/src/hand_class.rs`) — pure, rang le plus fort d'abord (`Rank` déjà `Ord`), `"XX"` pour une paire sinon `"XYs"`/`"XYo"`.
- `gr-store::repo::insert_hand_players` calcule `hand_class` **uniquement pour Hero** (même garde que `hole_cards` juste au-dessus) ; `gr-store::backfill::backfill_hand_class` (même squelette que `backfill_net_chips`, reparse `hand_raw`) pour les mains déjà importées, lancé dans un thread séparé au démarrage comme le retro-remplissage `net_chips`.
- `gr_analytics::fetch_hand_class_grid` (nouveau module `starting_hands.rs`) — requête dédiée (forme différente de `ReportRow`/`StatCell`, même raisonnement que `fetch_bb_defense_by_depth`) : fréquence (`COUNT(*)`), VPIP/PFR, résultat moyen (`AVG(net_bb)`), groupé par `hand_class`.
- `src-tauri::reports::get_starting_hands_grid_report` + `ui/src/components/HandClassGrid.tsx` (grille 13×13 CSS, convention standard lignes/colonnes A→2, diagonale = paires, triangle supérieur = suited, triangle inférieur = offsuit, teinte de gris proportionnelle à la fréquence via `color-mix`) — 5ᵉ entrée de l'écran Rapports (M7-1), rendue à part (forme différente du tableau générique).
- **Bug trouvé et corrigé au passage (30/09, décision de Frédéric)** : `StatCell::percentage()` renvoyait un ratio 0-100 alors que `ui/src/lib/format.ts::formatPercent` (utilisée par `Reports.tsx` depuis M7-1) attend un ratio 0-1 — l'écran Rapports affichait des pourcentages ×100 trop grands (ex. "2500 %" au lieu de "25 %"). Un seul point d'appel affecté, corrigé dans `gr-analytics::StatCell::percentage` (renvoie désormais `actions/opportunities` sans le ×100).

---

## M8 — Finitions et release v1.0

> **Ordre recommandé après la revue du 16/12 :** M8-0 → M8-12, M8-7, M8-8, M8-9 → M4-8, M5-5 → M8-11 → M8-10 → M8-2, M8-3, M8-6. Si le temps manque, M8-1, M8-4 et M8-5 glissent en V1.1.

### M8-0 · Correctif : gel de la fenêtre (commandes sur le thread principal, rattrapages) · M · `DONE` — le 16/12 (ADR-001)
Constaté le 16/12 via `just dev` : la fenêtre « ne répond pas » au démarrage. `backfill_seat_stats` (PR #63) retraite les 61 966 mains réelles dans **une seule transaction**, en tenant le mutex du writer SQLite du début à la fin (lent en build debug). Pendant ce temps, la commande synchrone `set_filter_state` attend ce mutex et fige toute la fenêtre. Rien n'étant validé avant la fin, fermer l'app fait tout repartir de zéro (probable cause de l'absence d'effet de la PR #63 le 30/09).

**Cause racine (revue du 16/12) :** les 38 commandes Tauri sont synchrones, donc exécutées par Tauri 2 sur le thread de la fenêtre. Conséquences au-delà des rattrapages :
- `import_paths` exécute tout l'import en masse sur ce thread : fenêtre figée pendant l'import, barre de progression jamais repeinte, et `cancel_import` ne peut pas s'exécuter avant la fin de l'import (annulation inopérante) ;
- les rapports lourds (5,4 s mesurées sur 2 M mains côté SQLite) et `reconstruct_analytics_index` figent aussi la fenêtre ;
- l'ADR-001 prévoyait « un seul writer (tâche dédiée) » ; l'implémentation est un `Mutex<Connection>` partagé.

**CA :**
- Toutes les commandes Tauri qui touchent la base ou font un calcul s'exécutent hors du thread de la fenêtre (`async` ou `#[tauri::command(async)]` + `spawn_blocking`).
- `import_paths` tourne en tâche de fond : progression visible et `cancel_import` effectif pendant l'import (test).
- Les trois rattrapages (`backfill_net_chips`, `backfill_hand_class`, `backfill_seat_stats`) traitent les mains par lots (~500) et relâchent le mutex du writer entre deux lots ; une interruption ne perd au plus qu'un lot.
- Les rattrapages s'exécutent l'un après l'autre dans un seul thread de fond.
- Une main non retraitable (relecture en échec, siège introuvable, bouton mort sans position) est marquée comme traitée et journalisée au niveau WARN (sans contenu de main, R-PRIVACY), au lieu d'être retentée à chaque lancement ([crates/gr-store/src/backfill.rs](../crates/gr-store/src/backfill.rs), les `continue` silencieux).
- `[profile.dev.package.*]` : `opt-level = 1` pour `gr-parser-winamax`, `gr-stats` et `gr-store` (comme `gr-equity`), pour que `just dev` reste utilisable sur le Celeron.
- Test : un rattrapage en cours n'empêche pas une écriture concurrente (`set_setting`) d'aboutir en moins de 1 s.

**Réalisé (16/12) :**
- Les 38 commandes sont en `#[tauri::command(async)]` (exécutées par Tauri sur son pool de threads). Le test `no_tauri_command_runs_on_the_window_thread` échoue si une commande synchrone est ajoutée. **Pas de test de bout en bout** de l'annulation d'un import depuis l'UI : la logique d'annulation est déjà couverte par `gr-ingest` (`stops_before_the_next_file_once_cancelled`) ; le blocage venait uniquement du thread d'exécution. À vérifier par Frédéric via `just dev` (import d'un dossier, puis Annuler).
- Rattrapages : lecture/reparse/calcul via le pool de lecture, sans le mutex du writer ; écriture par lots de 500 dans une transaction courte ; curseur `hand_id` ; passe terminée mémorisée dans `settings` (`backfill_done_net_chips`, `backfill_done_hand_class`, `backfill_done_seat_stats`). Test de concurrence sur tout le corpus (1683 mains) : 11,9 s d'attente avant, < 1 s après.
- Les mains non retraitables sont comptées (`BackfillReport::skipped`) et journalisées en WARN, mais les journaux restent vides tant que M8-7 n'est pas fait.
- Trouvé en validant via `just dev` sur les vraies mains : la mise à jour de `hand_class` (`WHERE hand_id = ? AND is_hero = 1`) passait par l'index `ix_hp_hero` et parcourait toutes les lignes Hero à chaque main (coût quadratique, 12 mains/s sur 61 966 mains ; défaut présent depuis M7-7). Corrigé (`+is_hero`), avec un test sur le plan de requête. Sur la vraie base, relire, décompresser et parser une main prend ~0,1 ms.
- L'écart avec l'ADR-001 (mutex partagé au lieu d'une tâche d'écriture dédiée) reste en place ; le mutex n'est plus tenu que pendant des écritures courtes. À consigner dans M8-11.

### M8-1 · Écran Paramètres complet · M · `DONE` — périmètre v1.0 le 16/12 (§13.9)
**Partie « Dossiers » (16/12)**, faite en premier à la demande de Frédéric : l'import n'existait que dans l'assistant de premier lancement (affiché une seule fois), aucun écran n'appelait `cancel_import`, et `settings.watched_roots` était absent de sa base (dernière main importée : 26/09) — son dossier Winamax n'était donc pas surveillé.
- Section « Dossiers surveillés » en tête des Paramètres (`ui/src/components/FoldersSection.tsx`) : liste des dossiers avec retrait, comptes Winamax détectés non encore surveillés avec « Ajouter », ajout d'un chemin manuel (vérifié par `folder_exists`).
- Ajouter un dossier : import complet (mains + summaries) avec progression et bouton « Annuler l'import », puis surveillance temps réel (même ordre que l'assistant M3-1 ; le dossier est surveillé même si l'import est annulé).
- « Importer maintenant » sur tous les dossiers surveillés ; l'écran réaffiche un import en cours après un changement d'écran (`is_import_running`).
- Backend : `get_watched_roots`, `folder_exists`, `is_import_running` ; un seul import à la fois (`import_already_running`, traduit) ; `set_watched_roots` normalise la liste (doublons insensibles à la casse) et arrête le watcher quand elle est vide (avant : le watcher continuait sur les anciens dossiers).
- Tests : 4 tests UI (`FoldersSection.test.tsx` : suggestions filtrées, progression + annulation, dossier inexistant refusé, import puis surveillance), 3 tests Rust (import unique, normalisation, `folder_exists`).

**Périmètre v1.0 validé par Frédéric (16/12)** et réalisé le même jour :
- **Import** : import temps réel on/off (persistant, respecté au démarrage et à l'ajout de dossiers, synchronisé avec le menu de la zone de notification) ; « garder actif en arrière-plan à la fermeture ».
- **Stats** : seuil de session (minutes, recalcul des sessions à la modification) ; seuil d'échantillon (grisage des Rapports et de la grille 13×13).
- **Résultats** : valorisation des tickets (faciale / zéro) et taille de la table finale, appliquées à tous les calculs (`gr-analytics::ResultsOptions`, Accueil, Résultats, Tournois, pivots).
- **Sauvegardes** : jour du mois (1 à 28), heure (0 à 23) et rétention réglables.
- **Affichage** : choix de la langue aussi dans Paramètres.
- **Maintenance** : dossier des données (exigé par l'ADR-007), taille de la base, compactage (`VACUUM`).
- Technique : `app_settings.rs` (un payload, une commande de mise à jour par clé, validation des bornes, code `invalid_setting` traduit), `maintenance.rs` ; champs réutilisables `SettingFields.tsx`.
- Tests : 4 tests Rust (défauts, bornes, options de résultats, valeur hors bornes), créneau de sauvegarde réglable, table finale réglable, `VACUUM` ; 3 tests UI (enregistrement immédiat, valeur refusée traduite, créneau de sauvegarde). Test de routage du détail d'un tournoi rendu robuste (délai de 5 s sous charge).

**Reporté en V1.1 :** mode de profondeur (joueur/effectif) et tranches de tapis (recalcul de toutes les mains, ADR-003), tranches de buy-in, unité bb/jetons, mode « couleurs sémantiques », dossier de sauvegarde, workers/priorité d'import. **V2 :** méthode de phase, profils de structure, éditeurs de benchmarks et de règles de classification, reconstruction des compteurs.

### M8-12 · Correctif : le watcher temps réel ne rattache pas les summaries · M · `DONE` — le 16/12 (§8.4, §8.5)
Trouvé le 16/12 pendant M8-1 : `gr-ingest::watch::scan_once` ne découvre que les fichiers de mains (`discover_hand_files`) et n'appelle jamais `import_summaries`. Un tournoi joué pendant que Graphite tourne n'a donc jamais son summary rattaché (place, gains, bounties, re-entries) : il reste `PROVISIONAL`, puis passe `INCOMPLETE` après 24 h (M2-6). Seul l'import en masse (`run_import`, assistant ou « Importer maintenant ») rattache les summaries. Les KPIs de résultats sont faux pour tout tournoi importé uniquement en temps réel.
**CA :**
- Le watcher détecte les fichiers `_summary.txt` nouveaux ou modifiés et les rattache à leur tournoi (même chemin que `run_import`), sans relire à chaque passage ceux déjà rattachés.
- Un tournoi joué en temps réel passe `COMPLETE` avec ses résultats dès l'écriture de son summary (test du watcher).
- Les tournois déjà marqués `INCOMPLETE` faute de summary sont rattrapés au premier passage si leur summary existe sur disque.

**Réalisé (16/12) :**
- `gr-ingest::import_new_or_changed_summaries`, appelée à chaque passage du watcher après les mains : ne traite que les summaries dont la taille ou la date de modification diffère de celles enregistrées dans `import_files` (`kind = 'SUMMARY'`, colonne prévue depuis M2-1). L'import en masse (`import_summaries`) enregistre aussi cette signature : le watcher ne refait pas ce qu'un import vient de faire.
- Un summary illisible (lu pendant que Winamax l'écrit) est enregistré et retenté dès que le fichier change ; une erreur SQLite n'est pas enregistrée (retentée au passage suivant).
- `hands://new` est aussi émis quand des summaries sont rattachés (`HandsNewPayload.summaries_attached`) : les écrans se rafraîchissent.
- Tests : watcher (summary écrit pendant que le watcher tourne → tournoi `COMPLETE`, un seul rattachement), summaries inchangés non retraités et modifiés retraités, tournoi `INCOMPLETE` complété, summary tronqué retenté seulement après modification.
- Au premier passage après mise à jour, le watcher rattache tous les summaries présents dans les dossiers surveillés (jamais enregistrés jusque-là) ; une seule fois.

### M8-2 · Sauvegardes mensuelles et restauration · M · `DONE` — le 16/12 (§17.2, D33)
**CA :**
- Backup à l'échéance ou au lancement suivant.
- `integrity_check` sur la copie.
- Rétention de 8.
- Restauration testée.
- Backup avant chaque migration.

**Réalisé (16/12) :**
- `gr-store::backup` : copie par l'API de backup en ligne SQLite en une seule étape depuis une connexion de lecture (cohérente même si l'import écrit), `PRAGMA integrity_check` sur la copie, compression zstd, fichiers `backups/graphite-<epoch_ms>-<monthly|manual|premigration>.db.zst`, rétention des 4 plus récentes (`settings.backup_retention`).
- Planification : **mensuelle, le 1er du mois à 12:00 heure de Paris, 4 sauvegardes conservées** (décision de Frédéric le 16/12, au lieu d'hebdomadaire/8 du PRD initial ; règle européenne de changement d'heure implémentée et testée), ou au premier lancement suivant ; vérifiée au démarrage puis toutes les 15 minutes ; événement `backup://done`. Les sauvegardes nommées `weekly` des premières builds du 16/12 sont lues comme mensuelles.
- Sauvegarde avant migration : `Store::open` sauvegarde une base existante qui a une migration en attente (pas une base neuve).
- Restauration : « Restaurer… » puis confirmation dans Paramètres → marqueur `restore.pending` → redémarrage → la base est remplacée avant ouverture, l'ancienne conservée (`graphite.db.before-restore-<epoch_ms>`, avec ses `-wal`/`-shm`). Une sauvegarde corrompue ou introuvable laisse la base courante intacte.
- UI : section « Sauvegardes » des Paramètres (liste, « Sauvegarder maintenant », restauration avec confirmation).
- Tests : 7 tests Rust (sauvegarde + restauration de bout en bout, rétention, sauvegarde inconnue, sauvegarde corrompue, créneau mensuel hiver/été/changement d'année et d'heure, aucun fichier temporaire laissé, échéance, sauvegarde avant migration) ; 2 tests UI.
- **Non fait / à vérifier :** jour, heure et rétention ne sont pas réglables depuis l'UI (section Sauvegardes complète de M8-1) ; le redémarrage réel après restauration n'est testé que manuellement (à vérifier par Frédéric via `just dev`).

### M8-3 · Traduction EN complète et relecture FR · M · `DONE` — le 16/12 (§17.5)
**Réalisé (16/12) :**
- Revue : les 313 clés existent en FR et en EN, mêmes variables ICU, aucun texte français resté dans l'anglais (vérifié par script). Mais **l'anglais était inaccessible de fait** : le sélecteur de langue de la barre existait, sans enregistrer le choix (retour au français à chaque lancement).
- Langue enregistrée (`settings.ui_language`, commandes `get_ui_language`/`set_ui_language`) et rechargée au démarrage ; attribut `lang` du document mis à jour.
- Formats `Intl` (montants, %, dates, heures) alignés sur la langue de l'app (`fr-FR` / `en-GB`) au lieu de celle de Windows ; devise toujours l'euro.
- Menu de la zone de notification (texte natif Rust) traduit FR/EN et reconstruit au changement de langue.
- Relecture : « (s) » remplacés par de vrais pluriels ICU (10 clés, FR et EN) ; « $/h » corrigé en « €/h » ; aide de l'index analytique débarrassée du jargon technique (« M7-6 », « backend »).
- Tests : pluriels FR/EN, sélecteur (enregistrement + formats), libellés du menu natif, langue par défaut et persistance.
- **Hors périmètre, noté dans « Idées / à trier » :** les messages d'erreur renvoyés par le backend restent en français.
### M8-4 · Campagne de performance · M · `BLOCKED(reprise en v1.1 : M9-13)` (§17.1)
**CA :** tableau NFR-P1 à NFR-P10 mesuré sur le Celeron avec 2 M mains synthétiques, toutes les cibles atteintes ou dérogations validées par Frédéric.

### M8-5 · Spike `gr-winmon` (préparation V2) · C · `TODO` (§19)
Énumération des fenêtres Winamax, correspondance titre → tournoi/table, événements de déplacement. Pas d'overlay.

**CA :** outil de diagnostic (Paramètres > Maintenance) qui liste les tables ouvertes et leur tournoi associé.

### M8-6 · README utilisateur + release v1.0.0 · M · `DONE` — tag `v1.0.0` le 16/12, zip validé par Frédéric le 17/12
Guide d'installation portable (dézipper, lancer, assistant), FAQ (langue du client, dossier History, WebView2), notes de version.

**CA :** tag `v1.0.0` → zip portable testé sur le PC de Frédéric et sur le PC d'un ami.

**Préparé (16/12) :**
- `README.md` réécrit pour les utilisateurs (il est copié dans le zip) : installation portable, SmartScreen, WebView2, emplacement des données et mode portable, écrans, sauvegardes, FAQ (langue du client, dossier History, mains absentes, Omaha/Expresso, fenêtre blanche, anglais, désinstallation), limites de la v1.0, résumé en anglais ; liens développeurs en fin de fichier.
- Notes de version `docs/release-notes/v1.0.0.md`, utilisées comme description de la release (`release.yml`, `body_path`).
- Version 1.0.0 : workspace Cargo, `tauri.conf.json`, `ui/package.json` ; CHANGELOG daté.
- **Écran Logs réalisé** (décision de Frédéric le 16/12, différé depuis M2-5) : erreurs d'import ouvertes (ou toutes), Reparser / Ignorer / Copier, emplacement du journal ; 2 tests UI.
- **Publié (16/12) :** tag `v1.0.0` sur le merge de la PR #78 ; workflow de release vert ; asset `graphite-v1.0.0-portable.zip` de 15 280 864 octets. Test du zip validé par Frédéric le 17/12.

### M8-7 · Correctif : les journaux applicatifs restent vides · M · `DONE` — le 16/12 (D32, §13.10)
Revue du 16/12 : `logs::init` installe un subscriber `tracing` vers le fichier tournant, mais tout le code journalise avec les macros `log::` (`log::info!`/`log::warn!` dans `src-tauri/src/lib.rs` et `analytics_duckdb.rs`), sans pont `log` → `tracing`. `tauri_plugin_log` n'est branché qu'en debug et n'écrit pas dans ce fichier. Résultat : `graphite.log.2026-12-16` fait 0 octet après démarrage ; en release, aucun avertissement ni erreur ne serait jamais enregistré. `gr-store`/`gr-ingest` ne journalisent rien.
**CA :**
- Un seul système de journalisation (`tracing` partout, ou pont `tracing-log`), plus de double `log`/`tauri_plugin_log`.
- Au démarrage, une ligne INFO (version, dossier de données) apparaît dans le fichier du jour, en debug comme en release (test).
- Les erreurs d'import, de rattrapage et de synchronisation DuckDB sont journalisées en WARN/ERROR, sans contenu de main au niveau INFO (R-PRIVACY).

**Réalisé (16/12) :**
- `tracing` partout dans `src-tauri` ; `tauri_plugin_log` et la dépendance directe `log` retirés ; pont `tracing-log` (`LogTracer`, niveau INFO) pour les macros `log::` de Tauri et des dépendances.
- Fichier tournant quotidien au niveau INFO, plus la console en debug (`just dev`).
- Ligne INFO au démarrage (version, dossier de données) ; WARN/ERROR pour les imports en échec (nombres seulement), les mains en erreur du watcher, les rattrapages (M8-0) et la synchronisation DuckDB.
- Test `info_events_and_log_records_reach_the_daily_file` : un événement `tracing` et une macro `log::` arrivent dans le fichier, le DEBUG est filtré.

### M8-8 · DuckDB dans la release et dans la CI · M · `DONE` — le 16/12 (ADR-002, R-NET)
Revue du 16/12 : M7-6 a mesuré ×44,3 sur 2 M mains (porte de décision ADR-002 : ×3), mais `release.yml` porte encore `TODO(M7-6): add --features analytics-duckdb` : la v1.0 sortirait sans DuckDB. La CI ne compile ni ne teste jamais la feature `analytics-duckdb` (les 4 tests d'équivalence SQLite/DuckDB ne tournent jamais). `duckdb_backend::open` ne désactive pas explicitement le chargement automatique d'extensions (non vérifié : risque R-NET).
**CA :**
- `release.yml` construit avec `--features analytics-duckdb` (ou la feature devient par défaut pour la release, conformément à ADR-002) ; taille de l'exe notée.
- La CI exécute `cargo clippy` et `cargo test -p gr-analytics --features analytics-duckdb` (job Windows).
- `duckdb_backend::open` fixe `autoinstall_known_extensions = false` et `autoload_known_extensions = false` (test qui vérifie ces réglages).

**Réalisé (16/12) :**
- `release.yml` : `cargo tauri build --no-bundle --features analytics-duckdb` ; la taille de `graphite.exe` est affichée dans le résumé du job. **Taille non mesurée localement** (build release trop long sur le Celeron) : à relever au premier tag.
- `ci.yml` (job Windows) : clippy de `graphite` + `gr-analytics` avec la feature, tests d'équivalence SQLite/DuckDB, et build Tauri avec les mêmes features que la release. La feature reste non activée par défaut : `just dev` et `cargo test --workspace` ne compilent toujours pas DuckDB.
- R-NET : **dans la build embarquée, `autoinstall_known_extensions` et `autoload_known_extensions` valaient `true` par défaut** (vérifié le 16/12) — `DuckDB` pouvait donc télécharger une extension si une requête en avait besoin. Les deux sont coupés à l'ouverture (`Config::enable_autoload_extension(false)`, `autoinstall_known_extensions = false`) ; test `extension_autoinstall_and_autoload_are_disabled`.

### M8-9 · Correctif : le détail d'un tournoi ne s'ouvre pas · M · `DONE` — le 16/12 (§13.3)
Bug noté pour la V1.1 le 30/09 (voir « Idées / à trier »), remonté en V1 après la revue du 16/12 : correctif de deux lignes. `ui/src/routes/tournaments.tsx` ne rend pas d'`<Outlet />`, donc `tournaments.$tournamentId.tsx` n'est jamais affiché (même cause que le Replayer en M7-3, PR #58).
**CA :** un clic sur un tournoi dans l'écran Tournois affiche son détail ; test de routage comme pour le Replayer.

**Réalisé (16/12) :** `tournaments.tsx` devient une route de mise en page (`<Outlet />`), la liste passe dans `tournaments.index.tsx`. Test `TournamentDetail.test.tsx` : à `/tournaments/42`, l'écran de détail s'affiche (rouge avant le correctif : la liste restait affichée). Le Replayer n'avait pas de test de routage ; ce test couvre désormais ce motif pour les tournois.

### M8-10 · KPIs de résultats : écarts avec le PRD §9.1 · S · `DONE` — le 16/12 (§9.1)
Revue du 16/12 de `crates/gr-analytics/src/kpis.rs` :
- **Freerolls et ROI :** le PRD dit « exclus du ROI (coût 0) mais comptés dans le volume et les gains ». Le code calcule `roi = profit / coût` avec un profit qui inclut les gains en freeroll : ces gains gonflent le ROI. **À trancher par Frédéric** (lecture du PRD) avant de corriger.
- **ABI :** divise le coût par un nombre de tournois qui inclut les freerolls, ce qui fait baisser l'ABI. À trancher avec le point précédent.
- **KPIs du PRD absents du moteur :** place moyenne, % de tables finales, meilleur gain, plus gros tournoi, €/heure (différés « à une story dédiée » en M5-1, jamais repris ; vérifier ce que les écrans Accueil/Résultats affichent déjà).
- **Tickets payés avec la valorisation ZERO :** `fees_cents` compte aussi les frais des bullets payés par ticket, alors que leur coût est 0 : `coût hors frais` peut devenir négatif. Jamais observé (aucun ticket dans le corpus).
**CA :** décisions de Frédéric consignées ici ; scénarios chiffrés au centime pour chaque cas (freeroll gagnant, ABI avec freerolls, ticket ZERO).

**Décisions de Frédéric (16/12) :** gains en freeroll **exclus du ROI** ; ABI **inchangé** (freerolls au dénominateur).

**Réalisé (16/12) :**
- `compute_results_kpis` : ROI, ROI hors frais, ROI prize pool et ROI bounties calculés sur les seuls tournois payants. Les gains en freeroll restent dans les gains totaux, le profit total et le nombre de tournois. ABI inchangé, documenté.
- Coût hors frais calculé par bullet et borné à 0 : un ticket valorisé à 0 ne le rend plus négatif.
- **Correction de la revue :** place moyenne, % de tables finales, meilleur gain et plus gros tournoi existent déjà (`gr-analytics::results::additional_kpis`, écran Résultats), €/h aussi (Accueil) ; ce point de la revue du 16/12 était erroné.
- Tests chiffrés au centime : freeroll gagnant + tournoi payant perdu (ROI -100 %, ABI 1,00 €), freeroll KO (ROI bounties non gonflé), ticket valorisé à 0 (pas de ROI hors frais négatif). PRD §9.1 mis à jour.

### M8-11 · Mise à jour du PRD et des ADR · M · `DONE` — le 16/12 (§0, §5, §7.4, §11)
Revue du 16/12 : le PRD n'a pas changé depuis le 26/09 alors que le périmètre V1 a bougé.
- §0 et §5 promettent encore en V1 : phases (M4-5), leaks (M7-2), tags (M7-4), classification des adversaires (M7-5), tous différés en V2. La promesse « aide à détecter les leaks » du résumé n'est plus tenue en V1.
- L'écran **Leaks** est un `ScreenPlaceholder` visible dans le menu : le masquer ou l'étiqueter « V2 » pour la v1.0.
- §11 Filtres : seules 3 dimensions sur ~17 sont livrées (M6-1 phase 1) ; décider lesquelles sont nécessaires en v1.0 (liste dans `docs/V2.md`).
- `docs/adr/` est vide : les ADR-001 à ADR-007 n'existent que dans PRD §7.4, alors que CLAUDE.md §2.7 demande `docs/adr/NNNN-titre.md` et que le code les cite. Soit extraire les ADR en fichiers, soit corriger CLAUDE.md. Ajouter à l'ADR-001 l'écart constaté (mutex partagé, voir M8-0).
**CA :** PRD passé en version 1.1 avec un historique des changements ; écran Leaks traité ; décision sur les filtres consignée ; ADR et CLAUDE.md cohérents.

**Décisions de Frédéric (16/12) :** écran Leaks **retiré du menu** en v1.0 ; **tous les autres filtres en V1.1**, avec une refonte de l'affichage du panneau pour une UX plus conviviale ; ADR **extraites en fichiers**.

**Réalisé (16/12) :**
- PRD 1.1 : historique des versions, §0 point 4 et §5 recalés sur le périmètre réel, §11 annoté (v1.0 = dates + profil Hero + presets), sections §10.5, §10.7, §12, §13.6, §14 marquées « (V2) », §7.4 réduit à un résumé renvoyant à `docs/adr/`.
- `docs/adr/0001` à `0007` + index ; écarts d'implémentation consignés : ADR-001 (mutex partagé, M8-0), ADR-005 (`en.toml` jamais créé, libellés en dur dans `hand.rs`).
- Entrée Leaks retirée de `ui/src/app/nav.ts` (route conservée) ; test du menu étendu.
- CLAUDE.md : périmètre (leaks/phases/tags/classification en V2) et mention `en.toml` corrigés.

---

## M9 — v1.1 « Fiabilité, cohérence et filtres » (`docs/ROADMAP.md`)

Stories revues une par une avec Frédéric le 17/12. **Livraison : une seule release v1.1** à la fin du jalon ; Frédéric teste chaque story via `just dev`. Les références `A-n` renvoient à l'audit UX/UI du 17/12 (`docs/ROADMAP.md`).

**Ordre de réalisation :**
- **Lot 1, corrections :** M9-0 → M9-1 → M9-5 → M9-2 → M9-3 → M9-15 → M9-6 → M9-4 → M9-7 → M9-14 (points 1 et 2).
- **Lot 2, filtres :** M9-8 → M9-9 → M9-12 → M9-10 → M9-11 → M9-11b (C).
- **Lot 3, socle :** M9-13 ; M9-14 (points 3 à 5) au fil de l'eau, clôturée en dernier.

### M9-0 · Correctif : mains Hold'em rejetées par le parser · M · `DONE` — le 17/12, test `just dev` par Frédéric à faire (§8.1)
Trouvé le 17/12 en cadrant M9-2 : 1 151 erreurs d'import ouvertes viennent de 10 fichiers Hold'em MTT normaux, donc ~1 150 mains absentes des stats, des all-in et de l'EV (les résultats en euros, issus des summaries, sont justes).
- 9 fichiers (« Hold'em [180 Max] », « Deepstack Hold'em ») : le nom de table est entre apostrophes et le nom du tournoi en contient une (`Table: 'Hold'em [180 Max](…)#16' 6-max …`) ; le parser coupe au premier `'` (erreur « parenthèse ouvrante de l'ID tournoi »).
- « Super Freeroll Stade 3 » (15 mains, erreur sur la big blind) et « TRIDENT SPACE KO » à 3 joueurs (8 mains, erreur sur « bets ») : causes à analyser.

**CA :**
- Le nom de table est découpé sur le dernier `'` avant ` N-max` ; les deux autres cas sont analysés et corrigés.
- Pour chaque cas : fixture minimal anonymisé (`tools/anonymize`) dans `fixtures/winamax/edge-cases/`, snapshot `insta`, `docs/formats/winamax.md` mis à jour (R-FORMAT, R-PRIVACY).
- Après mise à jour, les erreurs ouvertes sont reparsées automatiquement au démarrage (par lots, sans bloquer l'UI) : les mains arrivent en base, les erreurs passent en « résolues ».
- `cargo bench -p gr-parser-winamax` sans régression (avant/après dans la PR).

**Diagnostic (17/12) : le parser n'était plus en cause.** Les 3 motifs (apostrophe dans le nom, blindes sans ante, pseudo contenant un verbe d'action) ont été corrigés le 28/09 (PR #27, M3-1), avec fixtures et documentation. Le parser actuel lit les 10 fichiers sans erreur (1 371 mains). Les 1 151 erreurs dataient de l'import du 28/09 (parser 0.0.1) et n'avaient jamais été reprises :
- 5 fichiers (528 erreurs) : mains déjà réimportées depuis, erreurs simplement périmées ;
- 5 fichiers du compte **JamHeroCalI** (623 erreurs, **623 mains réellement absentes**) : ce dossier n'est plus surveillé depuis le 16/12 (fichiers `MISSING` dans `import_files`), donc jamais relus.

**Réalisé (17/12) :**
- `gr_ingest::reparse_stale_import_errors` : reparse par lots de 500 les erreurs `OPEN` enregistrées par une autre version du parser (`Store::list_stale_open_import_error_ids`). Une erreur toujours en échec reçoit la version actuelle (retentée seulement à la prochaine version du parser) ; sessions recalculées si des mains sont ajoutées.
- Lancée au démarrage dans le thread des rattrapages (après eux), puis notification de l'index DuckDB ; journal en nombres seulement (R-PRIVACY).
- Tests : erreur ancienne résolue une seule fois ; erreur toujours en échec non retentée avant la version suivante.
- **Sur une copie de la base de Frédéric :** 1 214 erreurs résolues (1 151 Hold'em + 63 Expresso déjà en base), 10 906 toujours en échec (Omaha, M9-2), en 19 s ; +623 mains (79 694 → 80 317), sans doublon ni nouveau tournoi ; second passage sans effet.
- Pas de changement du parser : fixtures, snapshots et bench inchangés (CA déjà couverts par M3-1).

### M9-1 · Format des nombres : un signe seulement sur les écarts · M · `DONE` — le 17/12, test `just dev` par Frédéric à faire (A-1)
`formatCents`, `formatPercent` et `formatBb` (`ui/src/lib/format.ts`) utilisent `signDisplay: 'exceptZero'` : 60 appels dans 12 fichiers affichent un « + » même sur un buy-in ou un VPIP.

**CA :**
- `format.ts` propose une variante signée et une non signée pour €, % et bb ; le choix est explicite à chaque appel.
- **Avec signe :** profit, ROI (toutes variantes), €/h, écart EV all-in, résultat d'une main, gains nets. **Sans signe :** buy-in, coût, frais, ABI, gains, bounties, tickets, meilleur gain, ITM, % de tables finales, stats en %, profondeur, tapis, EV en jetons, équité. Le « − » reste toujours affiché.
- « Période précédente » (Accueil) reprend le format du KPI.
- Axes des graphiques sans « + » et sans centimes (`400 €`).
- Tests unitaires (positif, négatif, zéro, absent ; FR et EN), tests d'écran mis à jour (buy-in sans « + »), captures avant/après des 8 écrans dans la PR.

**Réalisé (17/12) :**
- `format.ts` : les anciens `formatCents`, `formatPercent`, `formatBb` et `formatCentsPerHour` sont **supprimés** et remplacés par des paires explicites, `formatCentsAmount`/`formatCentsDelta`, `formatPercentRate`/`formatPercentDelta`, `formatBbAmount`/`formatBbDelta`, plus `formatCentsPerHourDelta` et `formatCentsAxis` (axes sans signe ni centimes). La suppression a fait signaler chaque appel par le compilateur : 56 appels reclassés dans 12 fichiers.
- Infobulles des courbes (profit cumulé, jetons cumulés) : signées ; axes : sans signe.
- Tests : `format.test.ts` (4 tests, FR et EN) ; `TournamentDetail.test.tsx` vérifie un buy-in `5,00 €` sans « + » et un profit `+1,25 €` ; `LanguageSwitcher.test.tsx` passé sur `formatCentsDelta`.
- Vérification visuelle sur la base réelle (`just dev`) : Accueil, Résultats (KPIs, pivot, G1 à G3), Tournois, Mains, Rapports, Replayer conformes. Captures conservées localement (non versionnées : elles contiennent des pseudos réels, R-PRIVACY).

### M9-5 · Messages d'erreur traduits · S · `DONE` — le 17/12, test `just dev` par Frédéric à faire (§17.5)
Toutes les commandes Tauri renvoient `Result<_, String>` (~117 conversions, 19 fichiers) : le texte français des `thiserror` est affiché tel quel, même en anglais. Seuls `import_already_running` et `invalid_setting` sont traduits.

**CA :**
- Type `CommandError { code, params }` dans `src-tauri`, exporté en TS (`ts-rs`), renvoyé par toutes les commandes.
- Catalogue de codes utilisateur (base indisponible, dossier introuvable, import en cours, sauvegarde/restauration impossible, réglage invalide, main ou tournoi introuvable, fichier illisible) ; repli `internal` avec renvoi vers le journal.
- Helper UI unique `errorMessage(err)`, clés `errors.<code>` en FR et EN, utilisé par tous les écrans.
- Le texte technique complet va dans le journal (WARN/ERROR, sans contenu de main, R-PRIVACY).
- Écran Logs : libellé traduit selon le code et l'élément attendu du `ParseError` ; message brut accessible via « Copier ». Les messages déjà stockés ne sont pas migrés.
- Tests : conversion d'une erreur de store en code ; `errorMessage` FR/EN et repli ; un écran affiche une erreur en anglais.

**Réalisé (17/12) :**
- `src-tauri/src/command_error.rs` : `CommandError { code, params }` et `ErrorCode` (13 codes : `internal`, `database_error`, `data_dir_unavailable`, `import_already_running`, `invalid_setting`, `unsupported_language`, `backup_file_error`, `backup_corrupted`, `backup_not_found`, `import_error_not_found`, `import_error_not_reparsable`, `analytics_unavailable`, `file_unreadable`), exportés en TS. Conversions depuis `StoreError`, `IngestError`, `AnalyticsError`, `serde_json::Error` et `io::Error` : le texte technique part dans le journal (WARN), seuls le code et des paramètres sûrs (chemin, nom de sauvegarde) vont à l'UI.
- Les 32 commandes renvoient `Result<_, CommandError>` ; les constantes texte `IMPORT_ALREADY_RUNNING`, `INVALID_SETTING`, `UNSUPPORTED_LANGUAGE` et les messages DuckDB en dur sont remplacés par des codes.
- UI : `ui/src/lib/errors.ts` (`errorMessage`, `isCommandError`, `hasErrorCode`, table `ERROR_CODES` exhaustive : un code ajouté côté Rust ne compile pas tant qu'il n'y est pas) ; clés `errors.<code>` FR/EN ; tous les affichages d'erreur passent par `errorMessage` (Dossiers, Sauvegardes, Maintenance, réglages, Paramètres, assistant). Toute erreur inconnue devient le message générique.
- Logs : libellé traduit par code d'import (`UNKNOWN_LINE`, `CHIP_MISMATCH`, `IO_ERROR`, sinon « Erreur de lecture ») à la place du message technique ; le reparse renvoie aussi le code (`ReparseOutcome::StillFailing { code, message }`). **Écart avec le CA :** l'« élément attendu » du `ParseError` (texte libre du parser, une soixantaine de variantes) n'est pas traduit ; il reste disponible via « Copier ».
- Tests : 3 tests Rust (codes et paramètres, erreurs d'ingest, sérialisation) ; `errors.test.ts` (FR/EN, repli, textes de tous les codes) ; préférences en anglais (« Value refused ») ; Logs (libellé traduit).
- Au passage : espace insécable littéral dans `TournamentDetail.test.tsx` (M9-1) remplacé par un échappement, signalé par `pnpm lint`.

### M9-2 · Omaha ignoré à l'import, écran Logs utilisable · M · `DONE` — le 17/12, test `just dev` par Frédéric à faire (A-5, §13.10)
Base de Frédéric au 17/12 : 12 120 erreurs ouvertes, dont 10 906 Omaha (33 fichiers) et 63 Expresso (4 fichiers). L'écran Logs charge toute la liste (~25 s, sans indicateur, non virtualisée).

**Décision de Frédéric (17/12) :** les 4 Expresso déjà importés **restent tels quels** dans les tournois ; seules leurs mains cessent d'être comptées comme erreurs.

**CA :**
- `detect()` est appelé à l'import (`gr-ingest`) : une main Omaha ou Expresso est ignorée sans créer d'erreur ; le résumé d'import indique le nombre de mains ignorées.
- Rattrapage unique au démarrage : les erreurs Omaha et Expresso existantes passent en « ignorées ».
- Écran Logs : **rien n'est préchargé.** À l'ouverture, seulement des compteurs par code et par statut (requête `COUNT`, < 200 ms) ; la liste détaillée se charge au clic sur « Afficher les logs ».
- Liste regroupée par fichier puis par code (avec le nombre d'erreurs), virtualisée et paginée ; actions « Reparser le groupe » et « Ignorer le groupe » ; indicateur de chargement ; affichage < 1 s avec 12 000 erreurs.
- Le compteur « erreurs non résolues » de l'Accueil mène à l'écran Logs.
- Tests : fichier Omaha importé sans erreur ; rattrapage ; écran sans préchargement ; regroupement et actions de groupe.

**Réalisé (17/12) :**
- `detect()` lit la variante de jeu dans l'en-tête de chaque main (`Detection::game`, `Game::HoldemNoLimit` / `Game::OmahaPotLimit`, motif ` - Omaha pot limit (` relevé sur les 33 fichiers Omaha de Frédéric) ; il ne valide que la première ligne. `gr-ingest` l'appelle sur chaque main : une main Omaha est ignorée sans erreur, comptée dans `hands_skipped` (progression, résumé d'import, message « N mains Omaha ignorées » dans Dossiers). Le reparse d'une erreur Omaha la passe `IGNORED`.
- Fixture réelle anonymisée (`tools/anonymize.py`) : `fixtures/out-of-scope/winamax/omaha-pot-limit/` (2 mains), rangée hors de `fixtures/winamax/` car les tests de snapshot, de fuzz et d'import y supposent du Hold'em. Documentée dans `docs/formats/winamax.md` (§4.1, §6 point 8).
- Rattrapage au démarrage (`ignore_out_of_scope_import_errors`, par lots de 500, avant le reparse des erreurs périmées de M9-0) ; sans effet une fois fait.
- Écran Logs : à l'ouverture, seulement les compteurs (par statut, et erreurs ouvertes par type, requête `COUNT … GROUP BY`) ; « Afficher les logs » charge les groupes par fichier puis par code ; « Voir le détail » charge une page de 50 erreurs du groupe ; « Reparser le groupe », « Ignorer le groupe » ; indicateurs de chargement. Nouvelles commandes `count_import_errors`, `list_import_error_groups`, `list_import_errors_in_group`, `reparse_import_error_group`, `ignore_import_error_group` (`list_import_errors` retirée).
- Le compteur « erreurs non résolues » de l'Accueil est un lien vers Logs.
- Mesures sur une copie de la base de Frédéric (mêmes requêtes) : compteurs 47 ms, groupes 43 ms (33 groupes ouverts, 47 en tout), page de détail 30 ms ; rattrapage : 10 906 erreurs Omaha ignorées en 0,5 s, 0 erreur ouverte ensuite.
- Perf (R-PERF, import touché) : test 100k mains synthétiques, même machine, même jour : **885 et 896 mains/s sur la branche, contre 690 sur `main`** ; pas de régression due à M9-2 (`detect()` ne lit que la première ligne). Mais la cible ≥ 1000 mains/s n'est plus tenue, déjà sur `main` (voir « Idées / à trier »).
- Tests : détection (Hold'em, Omaha sur la fixture, summary) ; import du fichier Omaha (0 erreur, 2 ignorées) ; rattrapage et reparse d'une erreur Omaha ; reparse de groupe ; requêtes du store (compteurs, groupes, pages, ignorer le groupe, en-têtes) ; écran Logs (compteurs seuls, liste à la demande, actions de groupe, pagination du détail, liste vide).
- **Écarts avec le CA :**
  - **Expresso non ignoré à l'import.** L'en-tête de main d'un Expresso est identique à celui d'un MTT (seul le summary porte `Mode : sng`), et ses mains se parsent correctement depuis le 28/09 : elles ne créent plus d'erreur. Les ignorer contredirait la décision de garder les Expresso importés. Les 63 erreurs Expresso avaient été résolues par M9-0.
  - **Pagination plutôt que virtualisation** : 50 fichiers par page de la liste, 50 erreurs par page d'un groupe ; aucune liste ne dépasse 200 lignes (règle CLAUDE.md §6).

### M9-3 · Positions : bouton mort, cas restants, CO à 4 joueurs, blinde morte · M · `DONE` — le 17/12, test `just dev` par Frédéric à faire (A-6, §10.4)
Base de Frédéric au 17/12 : 1 461 mains de Hero sur 79 694 sans position (tous les joueurs de la main sans position). 1 097 ont un **bouton mort** (le siège du bouton n'est pas parmi les joueurs servis) ; 364 restent à analyser (surtout à 4 et 5 joueurs).

**Décision de Frédéric (17/12) :** à 4 joueurs, le siège avant le bouton devient **CO** (aligné sur PokerTracker/HM3).

**CA :**
- Bouton mort : positions calculées à partir des blindes réellement postées (SB, BB, puis bouton virtuel).
- Les 364 autres cas sont analysés ; chaque motif réel est documenté dans `docs/formats/winamax.md` avec un fixture anonymisé (R-FORMAT). Un reste sans position éventuel est expliqué.
- CO à 4 joueurs, avec tentative de steal et défense comptées ; blinde morte : la BB n'est plus étiquetée SB.
- Tests DSL `hand!{}` pour chaque motif (cas positif et cas limite).
- Positions et flags recalculés par lots au démarrage (`run_batched`, M8-0), sans bloquer l'UI. Objectif : 0 main de Hero sans position, ou un reste expliqué.
- Contrôle croisé M4-8 rejoué, tableau des écarts avant/après dans la PR.
- Après M9-0, pour que les mains récupérées passent dans le même recalcul.

**Réalisé (17/12) :**
- Analyse des 1 479 mains de Hero sans position (1 461 au 17/12, plus les mains récupérées par M9-0), relues dans les fichiers Winamax : **toutes** ont un siège du bouton qui ne reçoit pas de cartes. Siège du bouton vide (≈ 1 100 mains), joueur arrivé sur le siège du bouton sans être servi (≈ 370, les « 364 autres cas » : le bouton est bien listé dans les sièges, mais ne paie pas l'ante), et ≈ 25 mains sans petite blinde postée. Trois fixtures réelles anonymisées (`edge-cases/dead-button-empty-seat`, `button-seat-not-dealt-in`, `dead-small-blind`), documentées dans `docs/formats/winamax.md` §4.3.
- `gr-stats::assign_positions` s'ancre sur les blindes postées : bouton virtuel = joueur servi avant la petite blinde (ou avant la grosse si la petite est morte, sans étiquette SB) ; repli sur le bouton annoncé si aucune grosse blinde n'est postée. À 4 joueurs, le siège avant le bouton est CO (ordre de retrait LJ, UTG+2, UTG+1, HJ, UTG).
- Recalcul unique de toutes les mains au démarrage (`recompute_seat_stats_after_m9_3`, `run_batched`) : 80 317 mains en 7 min 45 s sur une copie de la base, en arrière-plan.
- Résultat sur la copie : **0 main de Hero sans position** (1 479 avant). Répartition de Hero : CO 8 557 → 9 107, UTG 8 820 → 8 838, BTN 19 209 → 19 533, BB 18 888 → 19 216, SB 17 027 → 17 155, HJ 6 262 → 6 391.
- Contrôle croisé M4-8 rejoué (script mis à jour avec la même règle, réécrite indépendamment) :

  | stat | avant : Graphite / script (désaccords) | après : Graphite / script (désaccords) |
  |---|---|---|
  | ATS | 36,10 % / 36,03 % (197) | 36,00 % / 36,00 % (0) |
  | FSTEAL | 60,88 % / 60,95 % (56) | 60,93 % / 60,93 % (0) |
  | RSTEAL | 10,84 % / 10,82 % (56) | 10,77 % / 10,77 % (0) |
  | 9 autres stats | identiques (0) | identiques (0) |

  Écart maximal : 0,07 point avant, **0,00 après**.
- Perf (R-PERF, l'import calcule les positions) : test 100k mains synthétiques à 984 mains/s, contre 885–896 sur la branche M9-2 le même jour ; pas de régression (le surcoût est un parcours des postes de blindes par main).
- Tests : 6 tests `gr-stats/tests/positions.rs` (3 fixtures réelles, blinde morte avec bouton servi, CO à 4 joueurs avec steal et défense, tout le corpus : chaque joueur servi a une position et le bouton virtuel retombe sur le bouton annoncé pour les mains normales) ; test unitaire 4 joueurs → CO ; recalcul unique (`gr-store`) ; snapshots parser des 3 fixtures.

### M9-15 · Taille de la fenêtre : plus grande au premier lancement, mémorisée ensuite · S · `DONE` — le 17/12, test `just dev` par Frédéric à faire
La fenêtre s'ouvre en 800 × 600 (défaut Tauri) et occupe une petite partie de l'écran 2560 × 1440 de Frédéric (mise à l'échelle Windows à 100 %, vérifiée le 17/12 : 96 DPI ; le « 176 % » noté d'abord venait de la réduction des captures d'écran). Rien n'est mémorisé.

**CA :**
- Premier lancement : 50 % de l'écran courant, centrée, avec un minimum de 1024 × 700 (aussi taille minimale de la fenêtre).
- Taille, position et état agrandi enregistrés à la fermeture ou au masquage, réappliqués à l'ouverture suivante.
- Si la position enregistrée est hors des écrans actuels, la fenêtre revient centrée sur l'écran principal.
- Stockage dans la table `settings` (pas de `tauri-plugin-window-state`, qui écrit dans `%APPDATA%` et casserait le mode portable).
- Tests (fonctions pures Rust) : taille initiale selon l'écran, repli hors écran ; vérification manuelle redimensionner/fermer/rouvrir et agrandir/fermer/rouvrir.

**Réalisé (17/12) :**
- `src-tauri/src/window_state.rs` : « 50 % de l'écran » = la moitié de la **surface** de la zone de travail (chaque côté à ~71 %), centrée, bornée par la taille minimale (1024 × 700 logiques, aussi `minWidth`/`minHeight` de `tauri.conf.json`) et par l'écran. Géométrie (position extérieure, taille intérieure en pixels physiques, état agrandi) enregistrée en JSON dans `settings` (`window_geometry`) à la fermeture ou au masquage (`CloseRequested`) et avant « Quitter » depuis la zone de notification. Fenêtre agrandie : la taille normale déjà enregistrée est conservée ; fenêtre réduite : rien n'est écrit.
- La fenêtre est créée invisible (`visible: false`), placée dès l'ouverture de la base, puis affichée (pas de saut de taille à l'écran).
- Repli : si la barre de titre enregistrée n'est visible sur aucun écran actuel (second écran débranché, position au-dessus de l'écran), fenêtre centrée sur l'écran principal avec la taille du premier lancement ; l'état agrandi est conservé.
- 9 tests unitaires (taille initiale sur 3 écrans, minimum borné par un petit écran, réutilisation, agrandissement au minimum, hors écran, barre de titre au-dessus de l'écran, second écran, JSON).
- Vérification manuelle sur une copie de la base (application de dev, fenêtre pilotée par l'API Win32) : premier lancement 1 810 × 984 centrée sur l'écran 2560 × 1440 ; redimensionner/fermer/rouvrir → même position et même taille au pixel près ; agrandir/fermer/rouvrir → rouverte agrandie, taille normale conservée ; position hors écran → recentrée.

### M9-6 · Une seule barre de défilement, tableaux en pleine largeur · S · `DONE` — le 17/12, test `just dev` par Frédéric à faire (A-10)
`Tournaments.tsx` et `Hands.tsx` empilent un conteneur `overflow-x-auto` et un conteneur virtualisé `overflow-auto` (`minWidth: max-content`) : deux barres horizontales, en-tête désaligné. Le tableau Mains n'occupe que ~55 % de la largeur (colonnes de largeur fixe).

**CA :**
- Un seul conteneur défile dans les deux sens ; en-tête collé (`sticky`) et toujours aligné, en fenêtre agrandie comme réduite.
- Composant commun `VirtualTable` pour les deux écrans (le tri de M9-4 s'y branchera).
- Pleine largeur : les colonnes de texte (nom du tournoi, board) s'élargissent, les colonnes de chiffres gardent leur largeur.
- Virtualisation inchangée (≤ 200 lignes dans le DOM pour 80 000 mains).
- Test de structure (un seul élément qui défile, en-tête dedans) ; captures dans la PR.

**Réalisé (17/12) :**
- `ui/src/components/VirtualTable.tsx` : un seul conteneur `overflow-auto` ; dedans, une enveloppe `min-width: max-content; width: 100%`, l'en-tête `sticky top-0` (rôles `row`/`columnheader`) puis le corps virtualisé, tous sur la même grille CSS. Les colonnes se déclarent avec leur piste (`minmax(200px, 1fr)` pour le texte, `90px` pour les chiffres) ; chaque écran rend ses lignes (`Link` pour Tournois, ligne double-cliquable pour Mains) avec les propriétés fournies ; `onRangeChange` donne les lignes rendues (pagination des Mains).
- Tournois : le nom prend la largeur restante. Mains : tournoi (2 parts), board et tags (1 part chacun) s'élargissent ; les colonnes de chiffres gardent leur largeur.
- Tests : un seul élément qui défile et l'en-tête collé dedans ; même grille pour l'en-tête et les lignes ; ≤ 200 lignes dans le DOM pour 80 000 lignes, plage signalée.
- Vérification visuelle sur une copie de la base (application de dev) : fenêtre réduite → une seule barre horizontale, en-tête aligné en défilant dans les deux sens ; fenêtre agrandie → pleine largeur sans barre horizontale ; Mains chargées page par page jusqu'en bas. **Captures gardées en local** (données réelles, R-PRIVACY), pas dans la PR.

### M9-4 · Tri et ordre : Tournois, en-têtes triables, Rapports · M · `DONE` — le 17/12, test `just dev` par Frédéric à faire (A-3, A-4)
La liste des tournois est triée par `t.id` (`gr-analytics/src/home.rs`), donc dans l'ordre d'import. Les rapports sortent dans l'ordre alphabétique du `GROUP BY` (positions et tranches de profondeur).

**CA :**
- Tournois : tri par défaut sur la date de début, du plus récent au plus ancien ; ré-entrées groupées.
- En-têtes triables dans Tournois, Mains et le pivot de Résultats (croissant puis décroissant, flèche, tri numérique sur les valeurs, tri mémorisé par écran).
- Rapports : **ordre fixe**, sans tri par colonne (décision du 17/12). Positions EP, MP, LP, Blinds, puis « — » ; profondeurs dans l'ordre des bornes D24, pas du libellé.
- Tests : Tournois importés dans le désordre ; ordre des positions et des profondeurs ; tri numérique d'une colonne en euros.
- Exclu : tri côté serveur (voir M9-13), matrice open-shove (v1.2).

**Décision de Frédéric (17/12, pendant M9-4) :** dans l'écran Mains, chargé par pages depuis le serveur, **seule la Date est triable** (côté serveur, index existant) ; les autres colonnes des Mains deviennent triables avec le tri serveur complet de M9-13.

**Réalisé (17/12) :**
- Tournois : le plus récent d'abord côté backend (`get_tournaments_list`, tournois sans date en dernier, test « importés dans le désordre ») et par défaut à l'écran ; les ré-entrées restent une ligne par tournoi.
- `ui/src/lib/sort.ts` : clic = croissant, second clic = décroissant ; valeurs comparées par valeur (centimes, secondes, bb), textes dans l'ordre naturel, valeurs absentes toujours en dernier ; tri mémorisé par écran dans `settings` (`filter_state_sort.<écran>`, même commande que les filtres). `SortButton` : flèche du sens courant, `aria-sort` sur l'en-tête.
- Tournois : les 16 colonnes triables. Mains : Date triable (`get_hands_page` accepte `oldest_first`, même index dans les deux sens). Pivot de Résultats : 8 colonnes triables, la dimension garde son ordre naturel (tranches de buy-in, jours, heures, mois).
- Rapports : ordre fixe (`ui/src/lib/reportOrder.ts`) — EP, MP, LP, Blinds, puis « — » ; profondeurs par borne basse (`<10`, `10-15`… `100+`), quelles que soient les bornes D24 configurées.
- Tests : backend (tournois dans le désordre, page des mains la plus ancienne d'abord) ; `sort.test.ts` (sens, colonne en euros triée par valeur, absents en dernier, texte naturel) ; `reportOrder.test.ts` (positions, profondeurs, deux dimensions) ; `Tournaments.test.tsx` (ordre par défaut, tri Profit croissant puis décroissant, tri mémorisé et restauré).

### M9-7 · Lisibilité : petits échantillons, titres, infobulles, Glossaire · S · `DONE` — le 17/12, test `just dev` par Frédéric à faire (A-7, A-8)
**CA :**
- Nouveau réglage « Seuil d'échantillon des résultats (tournois) », 30 par défaut (Paramètres › Stats).
- Sous ce seuil, ROI (toutes variantes), ITM, €/h, place moyenne et % de tables finales sont grisés, avec une infobulle « Échantillon faible : N tournois (seuil 30) » : cartes de l'Accueil, KPIs de Résultats, chaque ligne du pivot. Profit, frais, ABI et nombre de tournois ne sont jamais grisés.
- Titres des graphiques sans les codes « (G1) »… « (G6) ».
- Glossaire `glossary.json` (FR et EN) : stats, KPIs, lignes préflop.
- Composant `Tooltip` accessible (survol et focus clavier, `aria-describedby`) sur les en-têtes des Rapports, de la colonne Préflop de Mains, du pivot et sur les titres des cartes KPI ; chaque infobulle a un lien « Voir le glossaire ».
- **Écran Glossaire** dans le menu (avant Paramètres) : toutes les définitions, regroupées par catégorie, avec recherche ; ouverture directe sur un terme.
- Tests : grisage au-dessus et en dessous du seuil ; chaque acronyme affiché a une entrée FR et EN ; infobulles accessibles au clavier ; chaque terme d'infobulle présent dans l'écran Glossaire.
- Exclu : intervalles de confiance du ROI.

**Réalisé (17/12) :**
- Réglage `min_results_sample` (30 par défaut, 1 à 10 000), Paramètres › Stats.
- `LowSample` : sous le seuil, ROI, ITM et €/h (cartes de l'Accueil), place moyenne et % de tables finales (Résultats, nombre de tournois de la période = somme du pivot par mois), ROI et ITM de chaque ligne du pivot sont grisés, avec l'infobulle « Échantillon faible : N tournois (seuil S) » et le lien vers le Glossaire. Profit, frais, ABI, coût et nombre de tournois ne sont jamais grisés.
- Titres des graphiques de Résultats sans « (G1) »… « (G6) ».
- Glossaire : `ui/src/locales/{fr,en}/glossary.json` (espace de noms i18next `glossary`), 44 termes en 5 catégories (résultats, stats préflop, stats postflop, lignes préflop avec les 14 étiquettes de `gr-stats`, table et échantillon), définitions reprises du PRD §9.1 et §10.2 ; liste ordonnée dans `ui/src/lib/glossary.ts`.
- `Tooltip`/`GlossaryTip` : survol et focus clavier, Échap pour fermer, `aria-describedby`, lien « Voir le glossaire » atteignable au clavier. Posé sur les titres des cartes KPI de l'Accueil, la place moyenne et le % de tables finales, les en-têtes des Rapports (mesures, position, profondeur), du pivot (le tri passe alors par une flèche à côté du libellé, pour ne pas imbriquer deux contrôles) et la colonne Préflop des Mains.
- Écran **Glossaire** (`/glossary`, menu avant Paramètres) : définitions par catégorie, recherche sans accents ni casse, `?term=` ouvre l'écran sur le terme mis en évidence.
- Au passage (`VirtualTable`) : la cellule d'en-tête ne tronque plus son contenu, ce qui coupait l'infobulle ; seul un en-tête texte est tronqué.
- Tests : réglage (défaut, bornes) ; grisage sous et au seuil ; infobulle au clavier (focus, `aria-describedby`, lien, Échap) et au survol ; chaque terme défini en FR et EN, chaque mesure des rapports et chaque étiquette de ligne préflop a son entrée ; l'écran Glossaire montre chaque terme, filtre et ouvre sur un terme.
- Vérification visuelle (copie de la base) : sur 7 jours (6 tournois), ROI, ITM et €/h grisés avec l'infobulle, profit et ABI normaux ; « Voir le glossaire » ouvre le Glossaire sur « Échantillon » ; infobulle de l'en-tête Préflop visible au-dessus des lignes.

### M9-8 · Période globale avec épinglage par écran · M · `TODO` (A-2, §11)
Aujourd'hui, `ui/src/lib/filters.ts` garde une période par écran ; les 5 commandes de rapports ne reçoivent ni période ni profil Hero.

**Décision de Frédéric (17/12) :** une période globale, que chaque écran peut épingler.

**CA :**
- Une période commune à Accueil, Résultats, Tournois, Mains et Rapports, mémorisée entre les sessions.
- Punaise dans la barre : fige la période de l'écran courant, indicateur « Période épinglée pour cet écran », désépinglage = retour à la période globale ; état mémorisé par écran.
- Premier lancement en v1.1 : la période globale reprend celle de l'Accueil, aucun écran épinglé (clé `settings`, pas de migration SQL).
- Rapports filtrés par période et profil Hero via `AnalyticsBackend`, en SQLite et en DuckDB (date de la main dans l'index DuckDB) ; tests d'équivalence avec un cas filtré ; barre de filtres affichée sur Rapports.
- La courbe de profit de l'Accueil suit le filtre.
- Détail d'un tournoi et Replayer restent sans barre de filtres.
- PRD §11 précisé : « filtre global partagé ; chaque écran peut l'épingler ».
- Tests : propagation, épinglage puis désépinglage, persistance, rapport filtré SQLite et DuckDB.
- R-PERF : temps des rapports avant/après dans la PR.

### M9-9 · Refonte de la barre de filtres · M · `TODO` (A-9, §11)
Reprend la demande du 30/09 (liste déroulante, période libre nommée) et la décision du 16/12 (M8-11).

**CA :**
- Liste déroulante unique de période : périodes prédéfinies, puis périodes enregistrées, puis « Période libre… ».
- « Période libre… » : fenêtre avec début, fin et nom facultatif. Avec un nom, la période est enregistrée ; sans nom, elle s'applique seulement.
- Renommer ou supprimer une période enregistrée depuis la liste (confirmation pour la suppression) ; présets existants repris.
- Punaise (M9-8) à côté de la période ; **profil Hero conservé dans la barre** (décision du 17/12).
- Bouton « + Filtres » avec compteur, qui ouvre un panneau latéral par sections (Tournoi, Main), fermeture par Échap, réinitialisation en un clic.
- Pastilles des filtres actifs, effaçables par ×, regroupées en « +N » au-delà de la largeur.
- Présets complets (période et filtres du panneau), format versionné, anciens présets lisibles.
- La barre tient sur une ligne dès 1024 px, sans barre de défilement ni libellé coupé.
- Utilisable entièrement au clavier, libellés FR/EN.
- Tests : période, période libre avec et sans nom, renommage, suppression, pastille, ancien préset, panneau au clavier.
- Livrée avec M9-10 (un panneau vide n'a pas de sens seul).

### M9-12 · Paramètres reportés de la v1.0 · S · `TODO` (§13.9, M8-1)
**CA :**
- **Mode de profondeur** Joueur ou Effectif (Effectif par défaut) : choisit entre `depth_bucket` et `eff_depth_bucket`, déjà stockées ; appliqué aux rapports et au filtre de M9-11.
- **Tranches de tapis :** éditeur de bornes (défaut D24, au moins 3 tranches, 10 au plus, bornes croissantes) ; recalcul par lots en arrière-plan (`UPDATE` depuis `stack_bb`/`eff_stack_bb`, sans relire les mains), progression visible ; libellés et ordre suivent. R-PERF : durée du recalcul sur la base de Frédéric (objectif < 1 min).
- **Tranches de buy-in :** même éditeur, appliquées au pivot, au graphique ROI par buy-in et au filtre de M9-10 (calcul à la volée).
- **Unité bb ou jetons :** Replayer, courbe de tapis du détail d'un tournoi, graphique jetons/EV.
- **Dossier de sauvegarde :** sélecteur Windows, vérification d'accès et test d'écriture ; anciennes sauvegardes laissées en place (décision du 17/12), lues avec les nouvelles pour la liste et la restauration ; bouton « dossier par défaut ».
- **Workers d'import : abandonné** (décision du 17/12 ; import > 1 000 mains/s, plus de workers ralentirait l'UI sur le Celeron). À rouvrir si M9-13 le justifie.
- Mode « couleurs sémantiques » : hors v1.1.
- Tests : validation des bornes, recalcul des tranches, mode de profondeur dans un rapport, unité sur le Replayer, dossier invalide refusé, restauration depuis l'ancien dossier.

### M9-10 · Filtres par tournoi · M · `TODO` (§11)
Base de Frédéric au 17/12 (820 tournois) : KO 766 / sans KO 54 ; turbo 344, normal 269, semi-turbo 205 ; freeroll 7 ; satellite 0 ; `tournaments.table_size` jamais renseigné ; aucun ticket.

**CA :**
- Structure unique `TournamentFilter` (`gr-analytics`, exportée en TS), transmise par toutes les commandes (Accueil, Résultats, Tournois, Mains, Rapports) et stockée dans le store de M9-8 (épinglage, présets).
- **Buy-in :** plage min–max sur le buy-in total, et cases par tranche (tranches de M9-12).
- **Format :** Classique, KO, Freeroll, Satellite (plusieurs choix) ; note sur la limite G4 (PKO, Mystery et Space non distingués par Winamax).
- **Vitesse :** valeurs documentées dans `docs/formats/winamax.md` (plusieurs choix).
- **Taille de table :** HU, 3-max, 5–6-max, 7–8-max, 9–10-max, Inconnue. Déduite (décision du 17/12) d'abord du **nom du tournoi** (« Trident » = 3-max, 333 tournois concordants ; « N-max »/« Nmax » seulement si N ≤ 10, pour écarter « [180 Max] », qui désigne le nombre d'inscrits), sinon du nombre de sièges le plus fréquent dans les mains. Écrite dans `tournaments.table_size` à l'import, plus un rattrapage par lots. Motifs documentés et testés, y compris « [180 Max] ».
- **Via ticket :** masqué tant qu'aucun tournoi payé par ticket n'existe en base.
- Index SQL ajoutés si les mesures le demandent, par une nouvelle migration (R-SCHEMA).
- Tests : chaque dimension seule et combinée ; KPIs au centime avec filtres ; équivalence SQLite/DuckDB ; déduction de la taille de table ; préset complet enregistré puis relu.
- R-PERF : Accueil, Résultats, Rapports avant/après (base réelle et 2 M mains synthétiques).

### M9-11 · Filtres par main · M · `TODO` (§11)
Ces filtres agissent sur les mains (Mains, Rapports, grille 13×13, écart EV), pas sur les résultats en euros.

**CA :**
- **Position :** individuelles (UTG, UTG+1, MP, HJ, CO, BTN, SB, BB) ou groupes (EP, MP, LP, Blinds), plusieurs choix, ordre de la table.
- **Profondeur :** tranches de M9-12, selon le mode de profondeur.
- **Situation préflop :** RFI, face à un open, face à une 3-bet, contre un steal, à partir des flags existants. **Squeeze et face à un limp reportés** (décision du 17/12).
- **All-in :** all-in avant la river, Hero devant ou derrière, écart EV inférieur ou supérieur à X bb ; mains terminées et importées uniquement (R-COMP-1).
- **Résultat :** gagnée ou perdue, taille du pot en bb.
- **Range en texte** (`AA-TT, AKs-ATs, KQo`), message clair si la saisie est invalide.
- **Section Main du panneau masquée** sur les écrans financiers (Accueil, Résultats, Tournois), décision du 17/12.
- Structure `HandFilter` à côté de `TournamentFilter`, en SQLite et DuckDB ; présets et pastilles de M9-9.
- Tests : chaque dimension seule et combinée, parseur de range (valides, invalides, plages, suited/offsuit), équivalence SQLite/DuckDB.
- R-PERF : avant/après sur 2 M mains avec filtres combinés.

### M9-11b · Grille 13×13 cliquable pour composer une range · C · `TODO` (§11)
**CA :** grille de sélection par clic et par glissement, synchronisée dans les deux sens avec la saisie texte de M9-11 ; utilisable au clavier ; tests de synchronisation. Peut glisser en v1.2.

### M9-13 · Campagne de performance (ex-M8-4) · M · `TODO` (§17.1)
**CA :**
- `gr-synth` génère des mains réalistes (flop, turn, river, abattages, all-in préflop et postflop), avec une répartition calquée sur la base réelle (part des flops, fréquence des all-in, 3-max et 6-max), graine fixe.
- NFR-P1 à P9 mesurés sur le Celeron, sur 2 M mains synthétiques et sur la base réelle, filtres de M9-10/M9-11 compris. **NFR-P10 sans objet** (compteurs HUD reportés en V2, M4-6).
- **P7 (liste des mains) :** si la cible n'est pas tenue, le chargement par pages **et** le tri côté serveur se font dans cette story (décision du 17/12).
- **Tri des Mains :** toutes les colonnes triables côté serveur (seule la Date l'est depuis M9-4, décision du 17/12), avec la cible P7 vérifiée sur chaque colonne.
- P1 et P9 simulés (12 tables en écriture parallèle), puis validés avec Frédéric pendant une vraie session de jeu.
- Chaque cible manquée : correctif simple dans la story, ou dérogation validée par Frédéric.
- Résultats dans `docs/validation/perf-v1.1.md` (machine, versions, méthode, chiffres bruts) ; `tools/perf.ps1` rejoue toute la campagne.

### M9-14 · Socle technique · S · `TODO` (revue du 16/12)
Constat du 17/12 (corrigé pendant M9-0) : les 10 crates `gr-*` activent déjà `clippy::pedantic` par `#![warn(clippy::pedantic)]` dans leur `lib.rs`, mais rien n'interdit `unwrap`/`expect` et rien n'est centralisé dans les `Cargo.toml` ; `gr-store` (4 fichiers) et `gr-ingest` (3 fichiers) appellent directement `gr_parser_winamax` ; 9 fichiers de tests UI, aucun test d'écran pour Accueil, Résultats, Tournois, Mains, Rapports, Replayer, Paramètres.

**CA :**
1. `[workspace.lints]` dans le `Cargo.toml` racine : `clippy::unwrap_used`, `expect_used` et `panic` en deny hors tests ; `clippy::pedantic` en warn sur les crates `gr-*`, déplacé depuis les `lib.rs`. `module_name_repetitions`, `must_use_candidate` et `missing_errors_doc` autorisés s'ils posent problème (décision du 17/12), les autres avertissements corrigés ou autorisés au cas par cas avec un commentaire. `just lint` reste vert.
2. `gr-store` et `gr-ingest` passent par le trait `RoomParser` et `detect()` ; dépendance directe à `gr-parser-winamax` retirée de `gr-store` si plus rien ne l'utilise.
3. Test de routage pour chaque entrée du menu, le détail d'un tournoi, le Replayer et le Glossaire.
4. Test d'écran minimal (données factices, état vide, état d'erreur) pour Accueil, Résultats, Tournois, Mains, Rapports, Replayer, Paramètres.
5. Test d'import : progression, annulation, refus d'un second import.
- Points 1 et 2 à la fin du lot 1 ; points 3 à 5 au fil du lot 2 (chaque story ajoute les tests de son écran), vérifiés en clôture.
- Aucun changement de comportement ; benchs sans régression.

---

## Après la v1.0
Voir `docs/ROADMAP.md` (validée le 17/12) : v1.1, v1.2, « Ensuite », V2 et V3+.

## Idées / à trier
_(Claude Code ajoute ici les idées hors périmètre rencontrées en cours de route.)_

- **Corpus tickets manquant (différé le 27/09, validé par Frédéric)** : aucun exemple de tournoi payé par ticket ni de satellite ayant rapporté un ticket dans les 620+ tournois du corpus M0-4. À refournir si Frédéric en rencontre un. Impact : M1-6 (parsing du ticket dans le summary) et M5-2 (métadonnées ticket) resteront limités à la saisie manuelle (PRD §8.6) tant qu'un exemple réel n'existe pas.
- **Fichier Winamax copié pendant un tournoi en cours** (M0-4, item 7) : nécessite une copie faite *avant* la fin du tournoi, donc impossible à obtenir après coup. À refaire la prochaine fois qu'un tournoi de Frédéric est en cours. Impact : le test de « lecture incrémentale d'un bloc de main incomplet » (M1-3) reste couvert par des troncatures synthétiques uniquement, pas encore par un vrai fichier partiel.
- **Fichier « Day 2 » de consolidation multi-flights** : jamais observé (Hero n'a pas atteint un Day 2 dans le corpus M0-4). Le comportement du parser sur un multi-flights reste donc non vérifié au-delà du Day 1 (`Type: flight`, `Flight ID` non nul).
- **Test UI flaky (M2-3, 28/09)** : `ui/src/app/AppShell.test.tsx` a timeout une fois en CI (`Test timed out in 5000ms`, jsdom `Window's scrollTo() method` non implémenté) puis est passé au rejeu sans aucun changement de code. Aucun fichier `ui/` n'a été touché dans M2-3 : non-reproductible localement, probablement un runner CI lent. À surveiller ; si ça se reproduit, augmenter `testTimeout` ou mocker `scrollTo` dans le setup de test.
- **Omaha/Expresso non rejetés proprement par `detect()`** (trouvé le 28/09 sur le premier import réel de Frédéric) : ~2765 mains Omaha (`_real_omaha_pot-limit`) et des mains Expresso échouent en `import_errors` (`UNKNOWN_LINE`, sans corruption de données — comportement sûr) au lieu d'être silencieusement ignorées. Le PRD §6 point 8 prévoyait déjà que `detect()` reconnaisse et rejette ces cas, jamais implémenté. Signal fiable pour Omaha : l'en-tête dit `Omaha pot limit` au lieu de `Holdem no limit` (déjà, de fait, ce qui fait échouer `parse_header_line` proprement). Pas de signal fiable dans le fichier de mains pour distinguer un Expresso d'un freeroll MTT normal (`Mode: sng` n'est que dans le summary) : nécessite soit d'attendre le rattachement du summary (M2-6, déjà fait) pour filtrer a posteriori, soit une story dédiée. `gr-ingest::import_one_file` n'appelle d'ailleurs pas `WinamaxParser::detect()` aujourd'hui (seul `parse_hand` est utilisé directement) : le brancher est un préalable si on veut un rejet au niveau fichier plutôt que par erreur individuelle.
- **`gr-synth` ne génère que des mains preflop-only** (constaté en M4-4, 29/09) : le seul motif implémenté (« tout le monde se couche sauf la BB », M2-4) n'atteint jamais le flop. Les mesures de perf différées (M2-3/M3-4/M4-3/M4-4) ne couvrent donc que le coût des flags préflop et le chemin de sortie rapide des flags postflop, jamais un parcours réel de rues postflop avec board/actions/abattage. À enrichir si un bench plus réaliste devient nécessaire (M4-4+ ou une story de perf dédiée).
- **Amélioration UX du panneau de filtres, notée pour la V1.1** (retour de Frédéric après test manuel de M6-1 via `just dev`, 30/09) : remplacer les boutons de preset de date + le formulaire de sauvegarde séparé par une **liste déroulante unique**. « Période libre » serait la dernière option de la liste ; la sélectionner ouvrirait une pop-up avec date de début, date de fin et un nom, à sauvegarder — la nouvelle période nommée réapparaîtrait alors directement dans la liste déroulante (plus besoin d'un second contrôle « enregistrer un preset » à côté). Périmètre UX à part entière, pas une correction de bug ; `FilterBar.tsx` (M6-1) resterait la base à modifier.
- **Bug de double barre de scroll horizontal** (retour de Frédéric après test manuel de M6-4/M6-5 via `just dev`, 30/09) : les tableaux virtualisés Tournois (`Tournaments.tsx`) et Mains (`Hands.tsx`) ont chacun deux barres de défilement horizontal (probablement le conteneur `overflow-x-auto` externe et le conteneur interne du virtualizer qui ont tous les deux une largeur `minWidth: 'max-content'` et peuvent tous les deux devenir scrollables), ce qui produit un « comportement étrange » signalé par Frédéric. Noté pour la V1.1 plutôt que corrigé dans l'immédiat (retour groupé avec l'item ci-dessus) — à investiguer : un seul des deux conteneurs devrait porter le scroll horizontal, probablement en retirant `overflow-x-auto`/`minWidth` du conteneur externe et en ne le gardant que sur celui qui contient l'en-tête + le corps virtualisé ensemble.
- **`/tournaments/$tournamentId` confirmée affectée par le même bug de route imbriquée que M7-3, noté pour la V1.1** (confirmé par Frédéric via `just dev`, 30/09) : `tournaments.$tournamentId.tsx` est imbriquée sous `tournaments.tsx` par la même convention TanStack Router (même préfixe de nom de fichier), et `Tournaments.tsx` (le composant de la route parente) ne rend pas de `<Outlet />` — exactement la construction qui empêchait le Replayer de s'afficher (corrigé le 30/09). Le clic sur un tournoi ne fait rien : l'URL change bien vers `/tournaments/$tournamentId` mais la liste reste affichée. **Correctif différé à la V1.1** (décision de Frédéric, regroupé avec les autres retours `just dev` ci-dessus) — **remonté en V1 le 16/12 : story M8-9** plutôt que corrigé dans l'immédiat. Même correctif que le Replayer à appliquer alors : `tournaments.tsx` en route de layout (`<Outlet />` seul) + nouvelle route index `tournaments.index.tsx` pour la liste actuelle.
- **Revue du 16/12 — `gr-store` dépend directement du parser Winamax** : `backfill.rs` appelle `gr_parser_winamax::WinamaxParser::parse_hand` quelle que soit la room de la main, au lieu de passer par le trait `RoomParser` (`gr-parser-api`). Sans effet en V1 (Winamax seul), mais à reprendre avant les parsers iPoker/888 de la V1.1.
- **Revue du 16/12 — couverture de tests UI faible** : 2 fichiers de tests pour 11 écrans. À renforcer au minimum sur le routage (deux bugs d'`<Outlet />` manquant, M7-3 et M8-9) et sur l'import (progression, annulation après M8-0).
- **Revue du 16/12 — `gr-synth` preflop-only et campagne M8-4** : rappel de l'entrée ci-dessus, la campagne de performance M8-4 ne mesurerait ni le postflop ni les all-in (calcul d'équité) tant que `gr-synth` ne génère pas de mains multi-rues.
- **Revue du 16/12 — calculs redondants dans `gr-stats`** : chaque fonction `compute_<code>` reconstruit la chronologie preflop (`preflop_steps`) et réappelle `assign_positions` ; ~11 fois par joueur et par main. Sans gravité aujourd'hui (import > 1000 mains/s), piste si M8-4 révèle un problème.
- **Revue du 16/12 — R-NOPANIC non vérifié mécaniquement** : la règle est respectée (aucun `unwrap`/`expect` hors tests dans les crates `gr-*`), mais seulement par discipline. Ajouter `clippy::unwrap_used` et `clippy::expect_used` en `deny` (hors `cfg(test)`) le garantirait en CI.
- **M4-8 (16/12) — position « CO » absente à 4 joueurs servis** : `gr-stats::position_labels` retire toutes les positions intermédiaires à 4 joueurs et nomme le siège avant le bouton `UTG`. PokerTracker/HM3 le nomment `CO` ; Graphite ne compte donc pas de tentative de steal (ATS) depuis ce siège, ni la défense correspondante (FSTEAL/RSTEAL). Impact mesuré < 0,1 point sur les mains de Frédéric. Changer l'ordre de retrait (garder `CO` avant `UTG`) modifierait les rapports par position. **Décision de Frédéric (17/12) : aligner sur PokerTracker/HM3** (roadmap v1.1, item 7). **Traité en M9-3 (17/12).**
- **M4-8 (16/12) — blinde morte** : sur une main sans small blind postée, la position est dérivée de l'ordre des sièges depuis le bouton ; le joueur qui poste la grosse blinde peut être étiqueté `SB`. Rare ; à traiter avec le cas « bouton mort » déjà noté (M4-3). **Traité en M9-3 (17/12).**
- **M8-11 (16/12) — refonte de l'affichage des filtres (V1.1)** : décision de Frédéric, tous les filtres au-delà de dates + profil Hero + presets arrivent en V1.1, **avec une refonte de l'affichage du panneau pour une UX plus conviviale** (rejoint la demande du 30/09 : périodes en liste déroulante, période libre enregistrée sous un nom). Liste des dimensions dans `docs/V2.md`.
- **M9-2 (17/12) — import sous la cible de 1000 mains/s, déjà sur `main`** : le test `perf_100k` (ignoré par défaut) mesure 690 mains/s sur `main` et ~890 sur la branche M9-2, contre 1166–1330 lors des dernières mesures (M4-3 à M5-4, septembre). La baisse vient d'une story intermédiaire non mesurée (M6 à M8 ?) ou de la machine. À investiguer dans la campagne de perf M9-13 (bisect sur ce test).
- **M9-2 (17/12) — 33 tournois Omaha comptés dans les résultats** : les summaries `*_real_omaha_pot-limit_summary.txt` (31 fichiers) sont rattachés comme des tournois MTT ; leurs buy-ins et gains entrent donc dans ROI, profit, ABI et nombre de tournois. Hors périmètre de M9-2 (qui ne traite que les mains). À trancher : les exclure des KPIs (filtre sur le nom du fichier ou la variante des mains), ou les garder comme dépenses réelles.
- **M8-3 (16/12) — messages d'erreur du backend non traduits** : les erreurs renvoyées par les commandes Tauri (`StoreError`, `IngestError`… via `e.to_string()`) sont en français et affichées telles quelles dans l'UI, même en anglais. À remplacer par des codes d'erreur traduits côté UI (comme `import_already_running`) ; candidat V1.1.
