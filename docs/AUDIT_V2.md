# Audit de l'application et plan de la V2 — 03/12/2026

Bilan établi en lisant le code de la branche `claude/v1.2` (version 1.2.33), pas seulement la
documentation. La version test qui en découle est sur la branche `claude/v2-test`.

---

## 1. Ce que fait l'application aujourd'hui

Une application de bureau Windows (Tauri 2 + React), hors ligne, en français, qui couvre :

| Domaine | Ce qui marche |
|---|---|
| **Intermède** (Guide de campagne) | Localités et trésoreries, bâtiments / étages / salles (construction, accélération, achat, amélioration, extensions), organisations et équipes, gestionnaires et salaires, recettes (tests de capitaux, encaissement jour par jour), prestige, vente / abandon / réparation, usure, absence. Référentiel : 78 salles, 22 équipes, 17 gestionnaires, 59 modèles de bâtiments, 14 d'organisations. |
| **Personnages** (Manuel des joueurs) | Fiches calculées pour les 11 classes du Core, multiclassage, classes de prestige, montée de niveau avec aperçu, dons, compétences, sorts, familiers, compagnon animal, acolytes et partisans. |
| **Inventaire et biens** | Inventaire par PJ avec conteneurs et charge, catalogue d'équipement, vente ; montures (table 7-9), véhicules, améliorations de navire. |
| **Aventure et combat** | Horloge d'aventure, santé et états, combat avec initiative, actions, sorts (métamagie, bâtons, baguettes), convocation d'alliés (116 créatures), formes animales, retour en arrière. |
| **Notes** | Notes de partie, chronologie, étiquettes, liens internes `[[objet:…]]` / `[[note:…]]`, panneau latéral Alt+N. |
| **Outils** | Journal d'événements complet (annuler / rétablir à l'infini), mode simulation, statistiques et courbes de patrimoine, export HTML / CSV, modèles personnels, 3 thèmes, mode daltonisme, mises à jour automatiques signées. |

**En chiffres** : environ 66 000 lignes de Rust (11 bibliothèques du cœur), 20 000 lignes
d'interface, **628 tests** automatiques, environ 132 commandes entre l'interface et le cœur.

**Points forts** : toutes les règles vivent dans le cœur (l'interface n'invente rien) ; chaque
donnée officielle porte sa source ; sauvegarde atomique (fichier `.bak` + écriture sûre) ;
historique intégral et annulable ; aucune règle codée en dur sans source trouvée.

---

## 2. Limites — la forme (interface)

1. **Pas de recherche globale.** On ne peut pas retrouver un sort, un don, un état, un PJ ou
   une note depuis n'importe où ; il faut savoir sur quelle page aller. *(corrigé en V2 test)*
2. **Navigation lourde** : 19 entrées dans la barre latérale, aucun raccourci de page, et
   l'application rouvre toujours le tableau de bord. *(corrigé en V2 test : Alt+1…5, dernière
   page retenue)*
3. **Fenêtres grises du système** pour 8 confirmations (`window.confirm` / `alert`) qui cassent
   le thème. *(corrigé en V2 test)*
4. **Erreurs brutes** : le texte technique de l'exception est affiché tel quel. *(adouci en V2)*
5. **Pas d'indicateur de chargement** : écran vide au lancement et sur certaines pages.
   *(corrigé au lancement en V2 ; reste à faire par page)*
6. **Textes trop petits pour la table** : beaucoup de 10-12 px (`jeu.css`, `inventaire.css`).
   L'échelle « Grande » existe mais grossit tout.
7. **Styles dispersés** : 270 styles écrits « en ligne » dans les pages (dont 61 dans Biens,
   41 dans Bâtiments) et 17 couleurs fixes : le rendu dérive d'une page à l'autre, et les
   thèmes ne s'appliquent pas partout.
8. **Fichiers d'interface géants** : `Combat.tsx` (1 320 lignes, 12 fenêtres dedans),
   `FicheComplete.tsx` (1 279), `api.ts` (1 311). Plus ils grossissent, plus les corrections
   sont risquées.
9. **Aucun accueil** pour un nouvel utilisateur ; un bouton « Importer une fiche PDF… (en
   développement) » reste visible.
10. **Onglets de fiche** non navigables aux flèches du clavier ; bouton fermer « ✕ » en
    caractère brut (lecteurs d'écran).

## 3. Limites — le fond (règles et fonctions)

1. **Jets saisis à la main** : dégâts et soins des sorts, dés de caractéristiques et de vie.
   Pas de lanceur de dés intégré (le choix « dés physiques » doit rester possible).
2. **Ennemis non modélisés** : le combat est en « théâtre de l'esprit » côté adversaires
   (ni PV, ni CA, ni actions). Pas de grille.
3. **Sorts à préparer** (magicien…), contresort, dissipation, résistance à la magie : non
   modélisés.
4. **Pouvoirs non chiffrés** : attaque sournoise, ki, ennemis jurés… affichés mais pas calculés.
5. **Import de fiches PDF** : ne reconnaît que 3 classes (ensorceleur, prêtre, druide) ; en pause.
6. **Intermède × fiches** : le travail du PJ, la promotion d'entreprise et la limite de
   recrutement par le Prestige ne sont pas faits (`docs/FICHES_PERSONNAGE.md`).
7. **Environ 120 points à confirmer** ouverts, répartis dans 6 fichiers (`POINTS_A_CONFIRMER_*`)
   et la page « Points à confirmer » de l'application n'en montre qu'une partie.
8. **Liens de notes** vers sorts, lieux, PNJ, combats : reconnus mais sans destination.
   *(sorts, dons, états et PJ : corrigé en V2 test)*

## 4. Limites — technique (invisible mais important)

1. **Lenteur à venir sur les longues campagnes** : chaque action recopie tout l'état ; annuler /
   rétablir rejouent tout le journal depuis le début ; le référentiel est recopié à chaque
   commande (38 copies). Sans effet aujourd'hui, sensible après des mois de jeu.
2. **Erreurs avalées au rechargement** : un événement devenu invalide (après une correction du
   référentiel) disparaît sans prévenir (`campagne/src/lib.rs:72`).
3. **Plantages possibles** : quelques `expect` / `unreachable!` dans les commandes ; un journal
   incohérent ferait fermer l'application au lieu d'afficher un message.
4. **Sauvegardes sans chaîne de migration** : format figé à 3, compatibilité assurée au cas par
   cas ; un fichier plus ancien n'est pas signalé.
5. **Documents périmés** : `REPRISE.md` date du 23/10 (54 tests, application « jamais vue ») ;
   `PLAN_AVENTURE_COMBAT.md` se dit « aucun code écrit » alors que le combat est livré ;
   `FICHES_PERSONNAGE.md` se dit temporaire. À rafraîchir ou archiver.
6. **Compilation locale impossible sur ce PC** : les outils C++ de Visual Studio (« Build Tools »)
   ne sont pas installés ; seule la compilation GitHub vérifie le cœur. Voir § 7.

---

## 5. Propositions de fonctionnalités

Inspirations : Foundry VTT, Roll20, D&D Beyond, Pathbuilder, Hero Lab, Fight Club, Archives of
Nethys, Obsidian, World Anvil. Effort : S (≤ 1 jour), M (quelques jours), L (semaines).
**Aucune nouvelle règle n'est inventée** : ce qui demande une règle non encore sourcée est
marqué « règle à sourcer ».

### À la table (pendant la partie)

| # | Idée | Inspiration | Pour le joueur | Effort |
|---|---|---|---|---|
| 1 | **Recherche globale Ctrl+K** : pages, PJ, notes, sorts, dons, états avec fiche et source | Foundry, AoN | Répondre à « que fait *Lenteur* ? » en 2 s, même en combat | S — **fait en V2 test** |
| 2 | **Bandeau « Groupe » épinglé** : PV, CA, états de chaque PJ, visible sur toutes les pages | D&D Beyond | Plus besoin d'aller sur la page Aventure pour voir qui va mal | S — **fait en V2 test** |
| 3 | **Bulles de règles au survol** : état ou action survolé → texte et source | AoN, Pathbuilder | Comprendre un état sans quitter la carte de combat | S — **fait en V2 test (clic sur un état, partout)** |
| 4 | **Lanceur de dés intégré**, en option à côté de la saisie de dés physiques, avec historique | Roll20, Fight Club | Jets de sorts et de soins calculés d'un clic | M — **amorcé en V2 test : dés dans Ctrl+K** |
| 5 | **Mode « table »** : textes ≥ 14 px, jauges agrandies, boutons d'action plus grands | — | Lisible sur une tablette posée sur la table | S — **fait en V2 test** |
| 6 | **Préparation des sorts du jour** avec listes enregistrées | Pathbuilder | Prêtre, druide, magicien prêts en 30 s | M — règle à sourcer pour le grimoire |

### Entre les séances

| # | Idée | Inspiration | Pour le joueur | Effort |
|---|---|---|---|---|
| 7 | **Résumé de séance automatique** : combats, sorts lancés, butin, jours écoulés, depuis le journal | Chronique Foundry | Un compte rendu prêt à partager au groupe | M |
| 8 | **Fiche imprimable / PDF** | Hero Lab | Une feuille papier de secours | M |
| 9 | **Assistant d'équipement de départ** depuis le catalogue (prix du Manuel) | D&D Beyond | Créer un PJ complet d'un trait | M — règle à sourcer : richesse de départ par classe |
| 10 | **Tableau des points à confirmer** : les ~120 points des 6 fichiers, filtres, bouton « Validé » | Tickets | Trancher les règles en suspens avec le MJ | S/M |
| 11 | **Liens de notes complets** : sélecteur de liens et aperçu Markdown en direct | Obsidian | Notes reliées aux règles, PJ et lieux | S/M (sorts/dons/états/PJ **faits en V2 test**) |
| 12 | **Calcul automatique de la charge** (table 7-4) | Hero Lab | Plus de saisie de la charge | S/M — arrondis à confirmer (FICHES 17) |

### Plus tard (gros chantiers)

| # | Idée | Effort |
|---|---|---|
| 13 | Adversaires modélisés et rencontre rapide (XP p. 397-399 déjà présent) — règle à sourcer : fiches de monstres (Bestiaire hors périmètre) | L |
| 14 | Carte de voyage et grille de combat | L |
| 15 | Effets 3D (three.js), sons sur le bus d'événements déjà prévu | M |
| 16 | Version MJ (plusieurs groupes, PNJ) | L |

### Fiabilité (technique, priorisé)

1. Référentiel partagé au lieu d'être recopié à chaque commande (gain immédiat, risque faible).
2. Instantanés d'état tous les N événements : annuler / rétablir et ouverture rapides.
3. Rapport de rechargement : lister à l'ouverture les événements devenus invalides au lieu de les
   ignorer ; remplacer les `expect` / `unreachable!` des commandes par des messages.
4. Découper `fiche.rs` (2 910 lignes, dont `calculer` ≈ 670) et `Combat.tsx`.
5. Chaîne de migrations de sauvegarde versionnée, testée sur des fichiers d'exemple.
6. Sortir les 270 styles en ligne vers des classes communes.

---

## 6. La version test (`claude/v2-test`)

Partie de `claude/v1.2` (1.2.33), sans toucher à cette branche ni publier de version.

**Nouveau**

- **Palette Ctrl+K** (aussi le bouton « Rechercher… » en haut) :
  - pages et actions (jour suivant, +7 j, +30 j, annuler, rétablir, notes, simulation, plein écran) ;
  - personnages (ouvre la fiche), notes (ouvre la note) ;
  - **règles du livre** : 34 états, ~620 sorts, ~180 dons du Manuel des joueurs, recherche sans
    accents (« epee » trouve « épée »), en français ou en anglais ; fiche complète à droite
    (temps d'incantation, portée, durée, jet de sauvegarde, niveaux par classe…) avec **la page
    du Manuel** ; bouton « Copier le lien pour les notes ».
  - Clavier : ↑ ↓ pour choisir, Entrée pour ouvrir, Échap pour fermer.
- **Liens de notes** `[[sort:Slow|Lenteur]]`, `[[don:Power Attack]]`, `[[etat:bleed]]` : un clic
  ouvre la fiche de la règle ; `[[pj:2]]` ouvre la fiche du personnage.
- **Bandeau « Groupe »** sous la barre du haut, pendant une aventure et sur toutes les pages sauf
  Aventure : nom, jauge de PV, CA, santé et états de chaque PJ. Un clic sur un état ouvre son
  texte du Manuel ; un clic sur un nom ouvre la page Aventure. Masquable (et réaffichable par Ctrl+K).
- **États cliquables** partout (cartes d'aventure et de combat, bandeau Groupe) : un clic ouvre le
  texte de l'état dans le Manuel des joueurs.
- **Dés dans la palette** : taper « 1d20+5 », « 2d6+3 » ou « 3d8-1+2d4 » puis Entrée ; le détail
  de chaque dé et les 8 derniers jets restent affichés. La saisie de dés physiques reste inchangée.
- **Lecture à la table** (Paramètres > Apparence) : aucun texte sous 13 px, petits boutons
  d'action agrandis ; se combine avec la taille de l'affichage.
- **Raccourcis** Alt+1 Aventure, Alt+2 Tableau de bord, Alt+3 Personnages, Alt+4 Inventaire,
  Alt+5 Notes. La dernière page ouverte est retrouvée au lancement suivant.
- **Confirmations dans le style de l'application** (supprimer une campagne, un PJ, une localité,
  un modèle, délier un acolyte, terminer l'aventure, abandonner un combat) : bouton rouge pour
  les actions destructrices, « Annuler » sélectionné par défaut.
- Messages d'erreur reformulés (« Action impossible : … ») et indicateur « Ouverture de la
  campagne… » au lancement.

**Dans le cœur** : nouveau module `vues::recherche` (6 tests) et commande `rechercher_regles`.
Aucune règle de jeu ajoutée ni modifiée : on cherche dans les textes du livre déjà présents.

**Choix faits sans validation (modifiables)**

- La palette propose d'abord les actions, puis personnages, règles, notes et pages.
- Entrée sur une règle copie son lien de note (le texte est déjà affiché à droite).
- Pages favorites Alt+1…5 fixées (Aventure, Tableau, Personnages, Inventaire, Notes) : à rendre
  personnalisables si besoin.
- Source des états : « Manuel des joueurs, appendice 2 » (le fichier ne donne pas la page VF).
  → **point à confirmer** : numéro de page de l'appendice 2 dans la VF.

---

## 7. Pour aller plus loin

- **Installer les « Build Tools » de Visual Studio** (charge de travail « Développement Desktop
  en C++ ») sur le PC permettrait de compiler et tester le cœur en local, et de lancer
  `npx tauri dev`. Sans eux, seule la compilation GitHub fonctionne.
- Ordre conseillé pour la suite : fiabilité 1 à 3 → dés reliés aux sorts et soins (4) →
  résumé de séance (7) → tableau des points à confirmer (10).
