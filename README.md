# Graphite

Tracker de poker **MTT** pour **Winamax**, sous Windows. Graphite lit vos historiques de mains en temps réel et calcule vos résultats (ROI, ITM, ABI, frais, bounties), votre EV all-in et vos stats par position et profondeur de tapis.

**100 % local :** aucune connexion à Internet, aucun compte, aucune donnée envoyée nulle part. Vos mains restent sur votre PC.

---

## Installation (version portable)

1. **Dézippez** `graphite-v1.0.0-portable.zip` où vous voulez (par exemple `Documents\Graphite`).
2. **Lancez** `graphite.exe`.
   - Windows peut afficher « Windows a protégé votre ordinateur » (l'application n'est pas signée) : cliquez sur **Informations complémentaires**, puis **Exécuter quand même**.
3. **Assistant de premier lancement :** Graphite détecte vos comptes Winamax, vous choisissez ceux à suivre et le nom de votre profil, puis il importe vos mains existantes. Les dossiers choisis sont ensuite surveillés en temps réel.

**Prérequis :** Windows 10 ou 11 (64 bits) avec **WebView2**. WebView2 est déjà présent sur Windows 11 et sur la plupart des Windows 10 à jour ; sinon, installez le « WebView2 Runtime » depuis le site de Microsoft.

### Où sont mes données ?

- Par défaut : `%LOCALAPPDATA%\Graphite\` (base de données, sauvegardes, journaux).
- **Mode portable :** créez un dossier `graphite-data` à côté de `graphite.exe` (ou lancez Graphite depuis une clé USB) ; les données y seront stockées.
- Le chemin exact est affiché dans **Paramètres › Maintenance**.

---

## Utilisation au quotidien

- **Pendant que vous jouez**, laissez Graphite ouvert : chaque main terminée apparaît en moins de 2 secondes, et les résultats de vos tournois sont rattachés dès que Winamax écrit le récapitulatif (summary).
- **Fermer la fenêtre ne quitte pas Graphite :** il continue d'importer en arrière-plan. Pour le quitter, clic droit sur son icône dans la zone de notification (près de l'horloge) › **Quitter**. Ce comportement se règle dans **Paramètres › Import**.

### Les écrans

| Écran | Contenu |
|---|---|
| **Accueil** | KPIs de la période (profit, ROI, ITM, ABI, frais, €/h, écart EV all-in), courbe de profit, dernière session, état de l'import |
| **Résultats** | Courbe de profit, jetons réels vs EV all-in, ROI par buy-in, distribution des places, volume, pivots (buy-in, vitesse, jour, heure, mois), export CSV |
| **Tournois** | Liste des tournois ; un clic ouvre le détail (évolution du tapis, all-in, mains, adversaires) |
| **Mains** | Toutes vos mains, avec tags ; double-clic pour les rejouer |
| **Rapports** | 4 rapports prédéfinis (préflop par position, open-shove par profondeur, c-bet, défense de BB) et la grille 13×13 des mains de départ |
| **Replayer** | Rejeu pas à pas d'une main, avec équité à l'all-in |
| **Logs** | Erreurs d'import (reparser, ignorer, copier) et emplacement du journal de l'application |
| **Paramètres** | Dossiers, import, stats, résultats, sauvegardes, profils Hero, langue, maintenance |

Les filtres de date et de profil Hero sont en haut de chaque écran.

### Sauvegardes

Graphite sauvegarde automatiquement sa base le **1er de chaque mois à 12 h** (ou au lancement suivant), ainsi qu'avant chaque mise à jour du format de la base, et garde les **4 plus récentes**. Le jour, l'heure et le nombre se règlent dans **Paramètres › Sauvegardes**, où vous pouvez aussi **sauvegarder maintenant** ou **restaurer** une sauvegarde (Graphite redémarre ; la base remplacée est conservée à côté).

---

## FAQ

**Mon client Winamax est en français, faut-il le passer en anglais ?**
Non. Winamax écrit ses historiques en anglais quelle que soit la langue du client ; Graphite les lit tels quels.

**Où Winamax range-t-il mes historiques ?**
Dans `%APPDATA%\winamax\documents\accounts\<votre pseudo>\history\`. Graphite les trouve tout seul ; vous pouvez aussi ajouter un autre dossier dans **Paramètres › Dossiers**.

**Mes nouvelles mains n'apparaissent pas.**
Vérifiez dans **Paramètres › Dossiers** que votre dossier est bien surveillé, et dans **Paramètres › Import** que l'import en temps réel est activé. **Importer maintenant** rattrape tout l'historique d'un coup.

**Des erreurs d'import apparaissent dans Logs pour des parties Omaha ou Expresso.**
C'est normal : la version 1.0 ne prend en charge que les tournois (MTT) de No Limit Hold'em. Ces mains sont ignorées sans rien abîmer.

**Graphite affiche une fenêtre blanche ou ne démarre pas.**
Installez ou réparez le **WebView2 Runtime** de Microsoft, puis relancez. Le journal du jour se trouve dans le dossier des données, sous `logs\`.

**Comment passer l'interface en anglais ?**
Sélecteur de langue en haut de l'écran, ou **Paramètres › Affichage**.

**Comment désinstaller ?**
Supprimez le dossier de `graphite.exe` et le dossier des données (`%LOCALAPPDATA%\Graphite\` ou `graphite-data`).

---

## Limites de la version 1.0

- Winamax uniquement, tournois MTT de No Limit Hold'em.
- Pas de HUD sur les tables, pas de détection automatique des leaks, pas de classification des adversaires : prévus pour la V2.
- Filtres limités aux dates et au profil Hero : les autres filtres arrivent en V1.1.

Les nouveautés de chaque version sont listées dans [`docs/CHANGELOG.md`](docs/CHANGELOG.md).

---

## English summary

Graphite is a 100 % local MTT poker tracker for Winamax on Windows. Unzip, run `graphite.exe`, and follow the first-launch wizard: it finds your Winamax accounts, imports your hands, then watches them in real time. Switch the interface to English with the language selector at the top of the screen or in **Settings › Display**. Requires Windows 10/11 (64-bit) with the WebView2 Runtime.

---

## Pour les développeurs

- Spécifications : [`docs/PRD.md`](docs/PRD.md) · Backlog : [`docs/BACKLOG.md`](docs/BACKLOG.md) · Décisions d'architecture : [`docs/adr/`](docs/adr/)
- Format des fichiers Winamax : [`docs/formats/winamax.md`](docs/formats/winamax.md)
- Conventions de développement : [`CLAUDE.md`](CLAUDE.md) · Commandes : `just dev`, `just check`, `just build`
