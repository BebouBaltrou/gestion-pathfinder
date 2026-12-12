# Guide de découverte de la V2 (à lire en premier)

Dix minutes pour faire le tour. Lancez l'exécutable de test (voir § 8), ouvrez votre campagne, puis :

1. **« Ce soir »** s'ouvre (Alt+1). Regardez le groupe, la colonne « À faire » et « Dernièrement ».
   Sur une campagne neuve, une liste « Premiers pas » vous guide.
2. **Changez d'espace** avec la barre du haut ou **Alt+1 à Alt+6**. Sous la barre, les onglets
   de l'espace. Chaque espace se souvient de la page où vous l'avez laissé.
3. Appuyez sur **Ctrl+K** et tapez « lenteur », puis « saignement », puis « 2d6+3 » et Entrée.
   Essayez aussi le nom d'un de vos héros ou d'une note.
4. **Héros** (Alt+3) : cliquez un médaillon, parcourez les onglets **Fiche**, **Inventaire**,
   **Compte et lieu**, **Notes** ; essayez « Imprimer » (« Microsoft Print to PDF » pour un PDF).
5. **Table** (Alt+2) : lancez une aventure ; le **bandeau Groupe** apparaît alors sur les autres pages.
   **Alt+T** passe en mode table (gros boutons Dégâts / Soin / Tour suivant). Cliquez un état pour lire
   sa règle. Onglets **Adversaires** (ennemis en saisie libre) et **Arbitre de magie**.
6. **Domaines** (Alt+4) : « Ce soir » › À faire › **Tour de gestion pas à pas** pour l'intermède.
7. **Chronique** (Alt+5) › Historique : la **frise** et le **résumé de séance** (à garder en note).
8. **Bibliothèque** (Alt+6) › Points à confirmer : les **règles en suspens** à trancher avec le MJ
   (dont les nouvelles M1 à M4 sur la magie).
9. **?** ou **F1** : tous les raccourcis. Paramètres › Apparence : thèmes, **Lecture à la table**,
   **Disposition** (revenir à la barre latérale si vous la préférez).

Dites ce qui vous plaît, ce qui gêne, ce qui manque : tout est réglable.

---

# Audit de l'application et plan de la V2 — 03-04/12/2026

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
   l'application rouvre toujours le tableau de bord. *(corrigé en V2 test : six espaces, Alt+1…6, dernière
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

## 6. Partie 2 — Vers une nouvelle application

Après lecture de l'audit, Antoine a demandé d'aller plus loin : **repenser l'application** plutôt que
la corriger, avec un soin particulier pour le visuel, la composition et une navigation qui ne repose
plus sur la seule barre latérale. Cette partie décrit la cible ; le § 7 dit ce qui est déjà codé.

### 6.1 Le constat

L'application d'origine est organisée **comme son code** : une page par module (localités,
bâtiments, organisations…), 19 entrées alignées à gauche. Or un joueur ne pense pas en modules mais
en **moments** : je prépare la séance, je joue, je gère mes domaines entre deux séances, je retrouve
ce qui s'est passé, je vérifie une règle. Chaque moment demande aujourd'hui de traverser 3 ou 4 pages.

### 6.2 Principes de la nouvelle application

1. **Organisée par moments, pas par modules** : six espaces au lieu de dix-neuf pages.
2. **Tout est à deux gestes** : un clic sur un espace, un clic sur un onglet — ou Ctrl+K et trois lettres.
3. **Rien n'est un cul-de-sac** : un PJ, un état, un sort, une note, une localité sont des liens
   partout où ils apparaissent ; chaque page renvoie vers les pages voisines.
4. **Une page d'accueil qui pense pour vous** : ce qui attend une décision remonte tout seul.
5. **La table d'abord** : grands chiffres, gros boutons, lecture de loin, mode sombre ou papier.
6. **Les règles restent au cœur** : l'interface n'invente rien ; chaque chiffre officiel garde sa source.

### 6.3 Architecture : six espaces

| Espace | Moment | Contenu | Raccourci |
|---|---|---|---|
| **Ce soir** | Avant / pendant la séance | Accueil : le groupe, ce qui attend, les chantiers, le fil récent, les notes épinglées | Alt+1 |
| **Table** | Pendant la séance | Aventure et combat (horloge, santé, sorts, objets, initiative) | Alt+2 |
| **Héros** | Pendant et entre | Personnages, inventaire, montures et véhicules, organigramme (acolytes, partisans) | Alt+3 |
| **Domaines** | Entre deux séances | Vue d'ensemble, localités, bâtiments, organisations, gestionnaires, recettes, modèles | Alt+4 |
| **Chronique** | Après | Notes, historique et résumé de séance, statistiques | Alt+5 |
| **Bibliothèque** | À tout moment | Référentiel du livre, règles en suspens | Alt+6 |

En plus : le **nom de la campagne** (en haut à gauche) ouvre la gestion des campagnes, la **roue**
ouvre les paramètres, **Ctrl+K** ouvre tout le reste. Chaque espace retient la page où on l'a laissé.

```
┌──────────────────────────────────────────────────────────────────────────────────────────┐
│ ✶ L'Éveil des Seigneurs… │ [Ce soir] Table  Héros  Domaines² Chronique Bibliothèque │ 🔍 Ctrl K │ 📅 14 Rova │ Notes │ ↶ ↷ │ ▶ Jour suivant │ ⚙ │
├──────────────────────────────────────────────────────────────────────────────────────────┤
│ Domaines │ Vue d'ensemble  Localités  Bâtiments  Organisations  Gestionnaires  Recettes² │
├──────────────────────────────────────────────────────────────────────────────────────────┤
│ Mialee ▬▬▬ 23/31 CA 16 [Secoué]   Valeros ▬ 12/44 CA 16                       Masquer │  ← bandeau Groupe (en aventure)
├──────────────────────────────────────────────────────────────────────────────────────────┤
│                              contenu de la page (pleine largeur)                         │
└──────────────────────────────────────────────────────────────────────────────────────────┘
```

### 6.4 Les grands parcours, repensés

- **Préparer la séance** (Ce soir) : un coup d'œil suffit — qui est blessé, qui peut monter de
  niveau, quel test de prestige attend, quelles recettes dorment, quel chantier finit bientôt.
  Chaque ligne a son bouton d'action.
- **Jouer** (Table) : la page Aventure reste le centre ; le bandeau Groupe suit sur toutes les pages,
  les états s'expliquent d'un clic, les dés se lancent dans Ctrl+K, une règle se lit sans quitter
  le combat. *À venir* : mode « table » plein écran (gros boutons Dégâts / Soin / Tour suivant).
- **Gérer les domaines** (Domaines) : la vue d'ensemble devient la porte d'entrée ; *à venir* :
  un « tour de gestion » guidé (avancer le temps → encaisser → décider des chantiers), et une vue
  carte des localités.
- **Se souvenir** (Chronique) : notes reliées aux règles et aux PJ par des liens, résumé de séance
  automatique enregistrable en note, statistiques. *À venir* : frise chronologique illustrée.
- **Vérifier une règle** (Bibliothèque ou Ctrl+K) : 34 états, ~620 sorts, ~180 dons avec la page du
  Manuel ; les règles en suspens réunies et filtrables pour les trancher avec le MJ.

### 6.5 Langage visuel

- **Trois ambiances** conservées (Carnet de voyage clair, Néon nocturne, Sombre d'origine) et
  appliquées à toute la nouvelle coquille : les nouveaux éléments n'utilisent que les jetons de
  couleur, jamais de couleur en dur.
- **Hiérarchie typographique** : titres en police de caractère (Fraunces / Chakra Petch selon le
  thème), texte en Inter, chiffres de jeu en gras et grands (PV, CA, niveau).
- **Une couleur, un sens** : or = action principale et espace actif ; rouge = danger, état
  préjudiciable ; ambre = attention ; vert = santé ; couleurs fixes des capitaux inchangées.
- **Cartes vivantes** : portrait ou initiale, chiffres clés à droite, jauge de PV en bas, badge
  « Niveau à monter » ; survol qui soulève légèrement la carte.
- **Mouvements sobres** : transition de 160 ms entre pages, apparition de la palette, respect du
  réglage « réduire les animations » de Windows.

### 6.6 Ce qui reste à faire pour une application vraiment nouvelle

| Étape | Contenu | Effort |
|---|---|---|
| A | **Fiche de personnage « vivante »** : une seule page par héros (fiche, inventaire, sorts, journal), en onglets internes, avec tous les liens vers les règles | L — **fait en V2 test** (onglets Fiche, Inventaire, Compte et lieu, Notes) |
| B | **Mode table plein écran** pour le combat : grandes cartes PJ, boutons Dégâts / Soin / Tour suivant, initiative en frise | M — **fait en V2 test** (Alt+T ; Dégâts, Soin et Tour suivant en grand) |
| C | **Tour de gestion guidé** pour l'intermède (assistant pas à pas) | M — **fait en V2 test** |
| D | **Frise chronologique** de la Chronique (séances, combats, achats, niveaux) | M — **fait en V2 test** (Historique en frise par jour) |
| E | Harmoniser les anciennes pages sur la nouvelle grille (sortir les 270 styles en ligne, cartes communes) | M — **fait en V2 test** (titres, sections, largeur ; 152 styles en ligne → 21 valeurs calculées) |
| F | Découper `Combat.tsx`, `FicheComplete.tsx`, `fiche.rs` pour accélérer les évolutions | M |
| G | Instantanés d'état et migrations de sauvegarde (fiabilité 2 et 5 du § 5) | M — **fait en V2 test** |

---

## 7. La version test (`claude/v2-test`)

Partie de `claude/v1.2` (1.2.33), sans toucher à cette branche ni publier de version. Chaque étape a
été compilée et testée par GitHub (tests du cœur, analyse stricte, essai de bout en bout Windows).

### Nouvelle composition

- **Six espaces** dans la barre du haut, **onglets** de l'espace actif juste en dessous, mémoire de la
  dernière page de chaque espace, **Alt+1…6**. Barre latérale d'origine disponible en option
  (Paramètres > Apparence > Disposition).
- **« Ce soir »**, nouvelle page d'accueil : en-tête de campagne avec les trois actions du moment
  (aventure, jour suivant, recherche), **le groupe** en cartes (portrait, race et classes, lieu, or,
  niveau, CA, PV et états en aventure, badge « Niveau à monter »), **à faire** (combat en cours,
  tests de prestige, alertes des localités, montées de niveau, règles à trancher), **chantiers en
  cours** avec barre d'avancement, **dernièrement** (fil des 7 dernières opérations), **notes
  épinglées**, **tuiles des espaces** avec leurs pages.
- **Espace Héros** : bandeau des personnages en médaillons (portrait ou initiale, point doré si un
  niveau attend), grand en-tête du héros choisi (race, classes, lieu, or, prestige ; niveau, PV, CA, XP
  en grands chiffres), création dans une fenêtre.
- **Fiche de héros vivante** : onglets internes **Fiche**, **Inventaire** (l'inventaire du héros, sans
  changer de page), **Compte et lieu**, **Notes** (toutes les notes qui parlent du héros, et une note
  rapide ajoutée à la feuille de session avec un lien vers lui).
- **Tour de gestion** (Ctrl+K « tour », ou « Ce soir » > À faire) : panneau à droite qui reste ouvert
  pendant qu'on travaille ; cinq étapes : faire passer le temps, encaisser les recettes, suivre les
  chantiers, régler les alertes, relire la période (résumé de séance). Chaque étape ouvre la bonne page.
- **Mode table, gestes en grand** : en mode table, « Prendre des dégâts » (rouge), « Se soigner »
  (vert) et « Tour suivant » deviennent de gros boutons ; cartes de PJ plus larges.
- **Harmonisation** : titres de page et de section dans la police de titre, filet sous le titre,
  largeur de page commune ; le bandeau Groupe ne double plus les cartes de « Ce soir ».
- **Frise de la Chronique** : l'historique se lit en frise, regroupé par jour de campagne.
- **Mode table** (Alt+T, ou le bouton en bas à gauche de la page Aventure) : l'aventure seule, agrandie,
  sans barres ; F11 pour le plein écran de Windows.
- Transitions douces entre les pages.

### Retrouver et comprendre

- **Palette Ctrl+K** (bouton « Rechercher… ») : pages, actions du jour, personnages, notes et
  **règles du livre** (34 états, ~620 sorts, ~180 dons ; recherche sans accents, en français ou en
  anglais ; fiche complète avec la page du Manuel ; « Copier le lien pour les notes »).
- **Dés** dans la palette : « 1d20+5 », « 2d6+3 », « 3d8-1+2d4 » puis Entrée ; détail de chaque dé et
  8 derniers jets.
- **Liens de notes** `[[sort:Slow|Lenteur]]`, `[[don:Power Attack]]`, `[[etat:bleed]]`, `[[pj:2]]`.
- **États cliquables** partout (cartes d'aventure et de combat, bandeau Groupe, accueil).

### À la table

- **Bandeau « Groupe »** en aventure, sur toutes les pages sauf Aventure (PV, CA, santé, états).
- **Lecture à la table** (Paramètres > Apparence) : aucun texte sous 13 px, boutons agrandis.
- **Confirmations dans le style de l'application** (bouton rouge pour ce qui détruit).

### Chronique et règles

- **Résumé de séance** (Chronique > Historique) : opérations d'une période regroupées par jour,
  copiables ou enregistrables en note de session.
- **Règles en suspens** (Bibliothèque > Points à confirmer) : les points des six documents de travail
  réunis, comptés et filtrables (domaine, statut, texte).

### Fiabilité (cœur)

- Le référentiel officiel est **partagé** au lieu d'être recopié à chaque commande.
- Un événement de l'historique qui ne peut plus être rejoué est **signalé** (bandeau orange avec le
  détail) au lieu d'être ignoré en silence.
- Nouveaux modules testés : `vues::recherche`, `vues::suivi_points`, résumé de séance,
  rapport de rejeu (+11 tests) ; l'essai de bout en bout vérifie aussi ces nouveautés.

### Dernières additions

- **Fiche imprimable** : bouton « Imprimer » sur l'en-tête du héros ; la page sort en noir sur blanc,
  sans barres ni boutons (« Microsoft Print to PDF » pour un PDF).
- **Dés intégrés** aux saisies : « 🎲 Lancer d20 » à côté des jets de d20 (sauvegardes, stabilisation…),
  et un champ « 2d6+3 » + « Lancer » à côté des totaux (dégâts, soins). La saisie d'un vrai dé reste possible.
- **Styles des anciennes pages** (Biens, Bâtiments, Recettes, Organisations) rangés en classes communes.
- **Instantanés d'état** : annuler / rétablir / ouvrir ne rejouent plus tout l'historique (un
  instantané toutes les 50 opérations) ; résultat vérifié identique au rejeu complet par des tests.
- **Migrations de sauvegarde versionnées** : chaîne explicite 1 → 2 → 3, et un fichier d'une version
  plus récente est refusé avec un message clair au lieu d'une erreur technique (tests).

### Confort

- **Aide des raccourcis** (touche « ? » ou F1, ou Ctrl+K « raccourcis »).
- **Premiers pas** sur « Ce soir » tant que la campagne est neuve : créer un héros, remplir sa fiche,
  fonder une localité, partir à l'aventure, épingler une note (masquable).

### Magie et adversaires

- **Arbitre de magie** (espace Table) : identification d'un sort à contrer (Art de la magie DD 15 +
  niveau), contresort par dissipation (+4 pour dissipation suprême), dissipation ciblée (effets du plus
  haut au plus bas niveau de lanceur), test de résistance à la magie. Règles relevées dans le Manuel
  des joueurs (p. 12, 207-208, 217, 287-288), calculées par le cœur (`vues::magie`, exemple du livre
  en test), chaque résultat cite sa page. Lectures ajoutées aux règles en suspens (M1 à M4) ; la formule
  du test contre la RM est un **point à confirmer**.
- **Adversaires en saisie libre** (espace Table) : nom, PV, CA, RM, initiative, états, notes ;
  dégâts et soins en nombre ou en dés (« 2d6+3 ») ; plusieurs adversaires d'un coup (« Gobelin 1, 2,
  3 ») ; RM reprise dans l'arbitre de magie. Aucune règle de monstre ; gardé sur cet ordinateur, par
  campagne, hors historique (choix de la version test, à faire entrer dans le journal si on le garde).

### Choix faits sans validation (tous modifiables)

- Noms des espaces (« Ce soir », « Héros », « Chronique », « Bibliothèque ») et répartition des pages.
- Disposition « Espaces » par défaut ; « Classique » en option.
- « Montures et véhicules » comme libellé de la page Biens dans la nouvelle disposition.
- Entrée sur une règle dans Ctrl+K copie son lien de note.
- Source des états : « Manuel des joueurs, appendice 2 » → **point à confirmer** : la page VF.
- Statut des règles en suspens déduit des mots des documents (« point à confirmer », « lecture à
  valider », « sûr », « décidé ») : une ligne mal classée se corrige dans le document.

---

## 8. Pour tester et pour la suite

- Test le plus simple : l'exécutable produit par GitHub (onglet *Actions*, dernière compilation de
  `claude/v2-test`, artefact « gestion-pathfinder-bureau-windows »). Il lit les vraies campagnes ;
  le format de sauvegarde ne change pas, mais une copie de `%APPDATA%\GestionPathfinder\campagnes`
  est conseillée.
- Avec les **Build Tools de Visual Studio** (charge « Développement Desktop en C++ »), `npx.cmd tauri dev`
  dans `desktop/` lance l'application avec rechargement à chaud.
- Ordre conseillé : F (découper les gros fichiers) → adversaires en saisie libre → règles de
  contresort et dissipation (à sourcer) → préparation des sorts du jour.
