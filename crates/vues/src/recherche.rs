//! Recherche de règles (palette Ctrl+K) : sorts, dons et états du Manuel des joueurs, en
//! français, avec leur source. Aucune règle n'est calculée ici : on cherche dans les textes du
//! livre déjà présents dans `data/core/fr/`.

use fiches::traductions::Traductions;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Genre d'un résultat de recherche de règles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum GenreRegle {
    Etat,
    Sort,
    Don,
}

/// Un résultat : de quoi afficher une ligne et, une fois choisie, la fiche complète.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct ResultatRegle {
    pub genre: GenreRegle,
    /// Nom anglais (ou identifiant pour les états) : clé stable.
    pub cle: String,
    pub titre: String,
    /// Courte ligne sous le titre (école et niveaux d'un sort, résumé d'un don…).
    pub sous_titre: String,
    /// Source dans le livre (« Manuel des joueurs, p. 245 »), quand elle est connue.
    pub source: Option<String>,
    /// Lignes « libellé : valeur » de la fiche (temps d'incantation, portée…).
    pub details: Vec<(String, String)>,
    /// Texte du livre.
    pub texte: String,
}

/// Les états préjudiciables en français (`data/core/fr/etats.json`).
fn etats_fr() -> &'static Vec<(String, String, String)> {
    static E: OnceLock<Vec<(String, String, String)>> = OnceLock::new();
    E.get_or_init(|| {
        let v: serde_json::Value =
            serde_json::from_str(include_str!("../../../data/core/fr/etats.json"))
                .unwrap_or_default();
        let mut out = Vec::new();
        if let Some(etats) = v["etats"].as_object() {
            for (id, e) in etats {
                if let (Some(nom), Some(texte)) = (e["nom"].as_str(), e["texte"].as_str()) {
                    out.push((id.clone(), nom.to_string(), texte.to_string()));
                }
            }
        }
        out
    })
}

/// Niveaux de sort par classe du Manuel des joueurs, en abrégé français (« Ens/Mag 3, Prê 2 »).
fn niveaux_sorts() -> &'static BTreeMap<String, String> {
    static N: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    N.get_or_init(|| {
        const CLASSES: [(&str, &str); 7] = [
            ("bard", "Bar"),
            ("cleric", "Prê"),
            ("druid", "Dru"),
            ("paladin", "Pal"),
            ("ranger", "Rôd"),
            ("sorcerer", "Ens"),
            ("wizard", "Mag"),
        ];
        let mut out = BTreeMap::new();
        for s in fiches::Referentiel::partage().tous_les_sorts() {
            let ens = s.niveaux.get("sorcerer");
            let commun = ens.is_some() && ens == s.niveaux.get("wizard");
            let mut morceaux: Vec<String> = Vec::new();
            if let (true, Some(n)) = (commun, ens) {
                morceaux.push(format!("Ens/Mag {n}"));
            }
            for (cle, abrege) in CLASSES {
                if commun && (cle == "sorcerer" || cle == "wizard") {
                    continue;
                }
                if let Some(n) = s.niveaux.get(cle) {
                    morceaux.push(format!("{abrege} {n}"));
                }
            }
            out.insert(s.nom_en.clone(), morceaux.join(", "));
        }
        out
    })
}

/// Minuscules sans accents, pour comparer « Lenteur », « lenteur » et « LÉNTEUR ».
pub fn replier(texte: &str) -> String {
    texte
        .replace(['œ', 'Œ'], "oe")
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'â' | 'ä' | 'á' | 'ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' | 'í' => 'i',
            'ô' | 'ö' | 'ó' => 'o',
            'ù' | 'û' | 'ü' | 'ú' => 'u',
            'ç' => 'c',
            'ÿ' => 'y',
            '’' => '\'',
            _ => c,
        })
        .collect()
}

/// Score de pertinence d'un nom pour une requête repliée (plus petit = meilleur), ou `None`.
fn score(nom: &str, requete: &str) -> Option<u32> {
    let n = replier(nom);
    if n == requete {
        Some(0)
    } else if n.starts_with(requete) {
        Some(1)
    } else if n
        .split(|c: char| !c.is_alphanumeric())
        .any(|mot| mot.starts_with(requete))
    {
        Some(2)
    } else if n.contains(requete) {
        Some(3)
    } else {
        None
    }
}

fn ligne(libelle: &str, valeur: &Option<String>) -> Option<(String, String)> {
    valeur
        .as_ref()
        .filter(|v| !v.trim().is_empty())
        .map(|v| (libelle.to_string(), v.clone()))
}

/// Cherche dans les états, les sorts et les dons (noms français et anglais). Les résultats
/// sont triés par pertinence, puis par genre et par nom ; au plus `limite`.
pub fn rechercher_regles(requete: &str, limite: usize) -> Vec<ResultatRegle> {
    let q = replier(requete.trim());
    if q.chars().count() < 2 {
        return Vec::new();
    }
    let t = Traductions::partage();
    let meilleur = |a: Option<u32>, b: Option<u32>| match (a, b) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (x, y) => x.or(y),
    };
    let mut trouves: Vec<(u32, ResultatRegle)> = Vec::new();

    for (id, nom, texte) in etats_fr() {
        if let Some(s) = meilleur(score(nom, &q), score(id, &q)) {
            trouves.push((
                s,
                ResultatRegle {
                    genre: GenreRegle::Etat,
                    cle: id.clone(),
                    titre: nom.clone(),
                    sous_titre: "État préjudiciable".into(),
                    source: Some("Manuel des joueurs, appendice 2 (états)".into()),
                    details: Vec::new(),
                    texte: texte.clone(),
                },
            ));
        }
    }

    for (nom_en, s) in t.tous_les_sorts() {
        if let Some(sc) = meilleur(score(&s.nom, &q), score(nom_en, &q)) {
            let mut ecole = s.ecole.clone();
            if let Some(sous) = &s.sous_ecole {
                ecole = format!("{ecole} ({sous})");
            }
            if !s.descripteurs.is_empty() {
                ecole = format!("{ecole} [{}]", s.descripteurs.join(", "));
            }
            let niveaux = niveaux_sorts().get(nom_en).cloned().unwrap_or_default();
            let sous_titre = if niveaux.is_empty() {
                ecole.clone()
            } else {
                format!("{ecole} · {niveaux}")
            };
            let details = [
                ("Niveau", &Some(niveaux).filter(|n| !n.is_empty())),
                ("Temps d'incantation", &s.temps_d_incantation),
                ("Composantes", &s.composantes),
                ("Portée", &s.portee),
                ("Cible ou zone", &s.cible),
                ("Durée", &s.duree),
                ("Jet de sauvegarde", &s.jet_de_sauvegarde),
                ("Résistance à la magie", &s.resistance_a_la_magie),
            ]
            .iter()
            .filter_map(|(l, v)| ligne(l, v))
            .collect();
            trouves.push((
                sc,
                ResultatRegle {
                    genre: GenreRegle::Sort,
                    cle: nom_en.to_string(),
                    titre: s.nom.clone(),
                    sous_titre,
                    source: t.source_vf("sorts", nom_en),
                    details,
                    texte: s.description.clone(),
                },
            ));
        }
    }

    for (nom_en, d) in t.tous_les_dons() {
        if let Some(sc) = meilleur(score(&d.nom, &q), score(nom_en, &q)) {
            let details = [
                ("Conditions", &d.prerequis),
                ("Normal", &d.normal),
                ("Spécial", &d.special),
            ]
            .iter()
            .filter_map(|(l, v)| ligne(l, v))
            .collect();
            trouves.push((
                sc,
                ResultatRegle {
                    genre: GenreRegle::Don,
                    cle: nom_en.to_string(),
                    titre: d.nom.clone(),
                    sous_titre: d.resume.clone().unwrap_or_else(|| "Don".into()),
                    source: t.source_vf("dons", nom_en),
                    details,
                    texte: d.avantage.clone().unwrap_or_default(),
                },
            ));
        }
    }

    trouves.sort_by(|(sa, a), (sb, b)| {
        sa.cmp(sb)
            .then(a.genre.cmp(&b.genre))
            .then_with(|| replier(&a.titre).cmp(&replier(&b.titre)))
    });
    trouves.into_iter().take(limite).map(|(_, r)| r).collect()
}

/// Fiche d'un pouvoir de lignage d'ensorceleur, d'après la source d'une ressource
/// (« lignage infernal, Hellfire (niveau 9) ») : nom français et texte du livre, sans rien calculer.
pub fn fiche_pouvoir_lignage(source: &str) -> Option<ResultatRegle> {
    static J: OnceLock<serde_json::Value> = OnceLock::new();
    let j = J.get_or_init(|| {
        serde_json::from_str(include_str!("../../../data/core/fr/ensorceleur.json"))
            .unwrap_or_default()
    });
    let reste = source.strip_prefix("lignage ")?;
    let (id, reste) = reste.split_once(", ")?;
    let pouvoir = reste.rsplit_once(" (niveau")?.0;
    let lignage = &j["lignages"][id];
    let p = &lignage["pouvoirs"][pouvoir];
    Some(ResultatRegle {
        genre: GenreRegle::Etat,
        cle: pouvoir.to_string(),
        titre: p["nom"].as_str()?.to_string(),
        sous_titre: format!(
            "Pouvoir du lignage {}",
            lignage["nom"].as_str().unwrap_or(id)
        ),
        source: Some("Manuel des joueurs, ensorceleur (lignages)".into()),
        details: Vec::new(),
        texte: p["texte"].as_str()?.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replier_retire_accents_et_majuscules() {
        assert_eq!(replier("ÉPÉE Bâtarde"), "epee batarde");
        assert_eq!(replier("Cœur"), "coeur");
    }

    #[test]
    fn fiche_feu_infernal() {
        let f = fiche_pouvoir_lignage("lignage infernal, Hellfire (niveau 9)").unwrap();
        assert!(f.titre.starts_with("Feu infernal"));
        assert!(f.texte.contains("18 m"));
    }

    #[test]
    fn requete_trop_courte_ne_renvoie_rien() {
        assert!(rechercher_regles("a", 20).is_empty());
        assert!(rechercher_regles("  ", 20).is_empty());
    }

    #[test]
    fn trouve_un_etat_avec_sa_source() {
        let r = rechercher_regles("saignement", 10);
        let etat = r
            .iter()
            .find(|x| x.genre == GenreRegle::Etat)
            .expect("l'état Saignement est trouvé");
        assert_eq!(etat.titre, "Saignement");
        assert!(etat.source.is_some());
        assert!(!etat.texte.is_empty());
    }

    #[test]
    fn trouve_un_sort_par_son_nom_anglais() {
        let r = rechercher_regles("acid splash", 10);
        let sort = r
            .iter()
            .find(|x| x.genre == GenreRegle::Sort && x.cle == "Acid Splash")
            .expect("Acid Splash est trouvé");
        assert!(sort.texte.contains("acide"));
        assert!(sort.source.as_deref().unwrap_or("").contains("p."));
    }

    #[test]
    fn correspondance_exacte_en_premier_et_limite_respectee() {
        let r = rechercher_regles("saignement", 3);
        assert!(r.len() <= 3);
        assert_eq!(r[0].titre, "Saignement");
    }

    #[test]
    fn score_prefere_debut_de_nom() {
        assert_eq!(score("Lenteur", "lenteur"), Some(0));
        assert_eq!(score("Lenteur", "lent"), Some(1));
        assert_eq!(score("Mur de feu", "feu"), Some(2));
        assert_eq!(score("Mur de feu", "zzz"), None);
    }
}
