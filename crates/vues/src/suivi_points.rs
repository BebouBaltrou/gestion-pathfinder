//! Suivi des règles en suspens : les points relevés dans les documents de travail
//! `docs/POINTS_A_CONFIRMER_*.md` (aventure, biens, combat, fiches, objets, sorts), réunis dans
//! une seule liste filtrable. On ne fait que lire ces documents : aucune règle n'est tranchée ici.

/// Où en est un point.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum StatutPointDoc {
    /// Question posée à l'utilisateur : rien n'est supposé.
    AConfirmer,
    /// Comportement implémenté d'après une lecture du livre, à valider.
    AValider,
    /// Décidé ou fait.
    Tranche,
    /// Règle relevée et appliquée telle quelle (« sûr »).
    Sur,
    /// Point gelé ou simple remarque.
    Note,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct PointDoc {
    pub domaine: String,
    pub fichier: String,
    pub section: String,
    pub numero: String,
    /// Texte du point (Markdown simple : gras, italique, code).
    pub texte: String,
    pub statut: StatutPointDoc,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct SuiviPoints {
    pub points: Vec<PointDoc>,
    pub a_confirmer: u32,
    pub a_valider: u32,
    pub tranches: u32,
}

const DOCUMENTS: [(&str, &str, &str); 6] = [
    (
        "Aventure",
        "POINTS_A_CONFIRMER_AVENTURE.md",
        include_str!("../../../docs/POINTS_A_CONFIRMER_AVENTURE.md"),
    ),
    (
        "Biens",
        "POINTS_A_CONFIRMER_BIENS.md",
        include_str!("../../../docs/POINTS_A_CONFIRMER_BIENS.md"),
    ),
    (
        "Combat",
        "POINTS_A_CONFIRMER_COMBAT.md",
        include_str!("../../../docs/POINTS_A_CONFIRMER_COMBAT.md"),
    ),
    (
        "Fiches",
        "POINTS_A_CONFIRMER_FICHES.md",
        include_str!("../../../docs/POINTS_A_CONFIRMER_FICHES.md"),
    ),
    (
        "Objets",
        "POINTS_A_CONFIRMER_OBJETS.md",
        include_str!("../../../docs/POINTS_A_CONFIRMER_OBJETS.md"),
    ),
    (
        "Sorts",
        "POINTS_A_CONFIRMER_SORTS.md",
        include_str!("../../../docs/POINTS_A_CONFIRMER_SORTS.md"),
    ),
];

/// Statut d'après les mots du document ; `None` si rien ne l'indique.
fn statut_de(texte: &str) -> Option<StatutPointDoc> {
    let t = texte.to_lowercase().replace('*', "");
    if t.contains("à confirmer") {
        Some(StatutPointDoc::AConfirmer)
    } else if t.contains("à valider") || t.contains("à vérifier") {
        Some(StatutPointDoc::AValider)
    } else if t.contains("décidé") || t.contains("validé") || t.contains("tranché") || t == "fait"
    {
        Some(StatutPointDoc::Tranche)
    } else if t.contains("sûr") {
        Some(StatutPointDoc::Sur)
    } else if t.contains("gelé") || t.contains("non modélisé") {
        Some(StatutPointDoc::Note)
    } else {
        None
    }
}

/// Statut d'un point de liste numérotée : une question tant qu'il n'est pas dit décidé ou fait.
fn statut_de_liste(texte: &str) -> StatutPointDoc {
    let t = texte.to_lowercase().replace('*', "");
    if t.contains("décidé")
        || t.contains("tranché")
        || t.contains("validé")
        || t.contains("fait le")
    {
        StatutPointDoc::Tranche
    } else if t.contains("gelé") {
        StatutPointDoc::Note
    } else if t.contains("à valider") {
        StatutPointDoc::AValider
    } else {
        StatutPointDoc::AConfirmer
    }
}

fn cellules(ligne: &str) -> Vec<String> {
    let l = ligne.trim().trim_start_matches('|').trim_end_matches('|');
    l.split('|').map(|c| c.trim().to_string()).collect()
}

fn est_separateur(ligne: &str) -> bool {
    ligne
        .chars()
        .all(|c| matches!(c, '|' | '-' | ':' | ' ' | '\t'))
}

/// Lit un document : lignes de tableau portant un statut, et listes numérotées.
pub fn lire_document(domaine: &str, fichier: &str, texte: &str) -> Vec<PointDoc> {
    let mut points = Vec::new();
    let mut section = String::new();
    let mut entete: Option<Vec<String>> = None;
    // point de liste en cours : (numéro, texte)
    let mut en_cours: Option<(String, String)> = None;

    let pousser = |points: &mut Vec<PointDoc>, section: &str, numero: String, t: String| {
        let statut = statut_de_liste(&t);
        points.push(PointDoc {
            domaine: domaine.to_string(),
            fichier: fichier.to_string(),
            section: section.to_string(),
            numero,
            texte: t,
            statut,
        });
    };

    for ligne in texte.lines() {
        let brute = ligne.trim_end();
        let debut = brute.trim_start();
        let numero_liste = debut
            .split_once(". ")
            .filter(|(n, _)| {
                !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) && brute == debut
            })
            .map(|(n, reste)| (n.to_string(), reste.to_string()));

        // Fin d'un point de liste : ligne vide, titre, tableau ou nouveau numéro.
        let continue_liste = en_cours.is_some()
            && !debut.is_empty()
            && numero_liste.is_none()
            && !debut.starts_with('#')
            && !debut.starts_with('|')
            && brute.starts_with(' ');
        if continue_liste {
            if let Some((_, t)) = en_cours.as_mut() {
                t.push(' ');
                t.push_str(debut);
            }
            continue;
        }
        if let Some((n, t)) = en_cours.take() {
            pousser(&mut points, &section, n, t);
        }

        if let Some(titre) = debut.strip_prefix("## ") {
            section = titre.trim().to_string();
            entete = None;
            continue;
        }
        if debut.starts_with('#') {
            entete = None;
            continue;
        }
        if debut.starts_with('|') {
            if est_separateur(debut) {
                continue;
            }
            let c = cellules(debut);
            if entete.is_none() {
                entete = Some(c);
                continue;
            }
            let h = entete.as_ref().expect("en-tête lu");
            let col_statut = h.iter().position(|x| x.to_lowercase().contains("statut"));
            let statut = match col_statut {
                Some(i) => c.get(i).and_then(|s| statut_de(s.as_str())),
                None => statut_de(debut),
            };
            let Some(statut) = statut else { continue };
            let numero = c
                .first()
                .filter(|x| !x.is_empty() && x.chars().all(|ch| ch.is_ascii_digit()))
                .cloned()
                .unwrap_or_default();
            let texte_point = c
                .iter()
                .enumerate()
                .filter(|(i, x)| {
                    Some(*i) != col_statut && (*i != 0 || numero.is_empty()) && !x.is_empty()
                })
                .map(|(_, x)| x.as_str())
                .collect::<Vec<_>>()
                .join(" — ");
            points.push(PointDoc {
                domaine: domaine.to_string(),
                fichier: fichier.to_string(),
                section: section.clone(),
                numero,
                texte: texte_point,
                statut,
            });
            continue;
        }
        entete = None;
        if let Some(debut_liste) = numero_liste {
            en_cours = Some(debut_liste);
        }
    }
    if let Some((n, t)) = en_cours.take() {
        pousser(&mut points, &section, n, t);
    }
    points
}

/// Tous les points des six documents de travail, avec les totaux par statut.
pub fn suivi_points() -> SuiviPoints {
    let points: Vec<PointDoc> = DOCUMENTS
        .iter()
        .flat_map(|(domaine, fichier, texte)| lire_document(domaine, fichier, texte))
        .collect();
    let compter = |s: StatutPointDoc| points.iter().filter(|p| p.statut == s).count() as u32;
    SuiviPoints {
        a_confirmer: compter(StatutPointDoc::AConfirmer),
        a_valider: compter(StatutPointDoc::AValider),
        tranches: compter(StatutPointDoc::Tranche),
        points,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXEMPLE: &str = "# Titre

Intro.

## Santé (p. 189)

| # | Règle | Implémentation | Statut |
|---|---|---|---|
| 1 | À 0 PV : chancelant | État « staggered » | sûr |
| 2 | Stable puis dégâts | Rien | **point à confirmer** |
| 3 | Soin stabilise | Soin ≥ 1 PV | lecture à valider |

## Sources

| Donnée | Source |
|---|---|
| Vitesse | Manuel, p. 163 |

## Liste

1. **Traits alternatifs** : absents du Core.
   Veux-tu étendre le périmètre ?
2. **Moyenne des PV** : décidé le 24/10, maximum au niveau 1.
";

    #[test]
    fn lit_tableaux_et_listes() {
        let p = lire_document("Combat", "X.md", EXEMPLE);
        assert_eq!(p.len(), 5, "{p:#?}");
        assert_eq!(p[0].statut, StatutPointDoc::Sur);
        assert_eq!(p[0].numero, "1");
        assert_eq!(p[0].section, "Santé (p. 189)");
        assert!(p[0].texte.starts_with("À 0 PV"));
        assert_eq!(p[1].statut, StatutPointDoc::AConfirmer);
        assert_eq!(p[2].statut, StatutPointDoc::AValider);
        assert_eq!(p[3].statut, StatutPointDoc::AConfirmer);
        assert!(p[3].texte.contains("Veux-tu étendre"));
        assert_eq!(p[4].statut, StatutPointDoc::Tranche);
        assert_eq!(p[4].section, "Liste");
    }

    #[test]
    fn tableau_de_sources_ignore() {
        let p = lire_document("Biens", "X.md", EXEMPLE);
        assert!(p.iter().all(|x| x.section != "Sources"));
    }

    #[test]
    fn les_six_documents_sont_lus() {
        let s = suivi_points();
        for d in ["Aventure", "Biens", "Combat", "Fiches", "Objets", "Sorts"] {
            assert!(
                s.points.iter().any(|p| p.domaine == d),
                "aucun point pour {d}"
            );
        }
        assert!(s.a_confirmer > 0);
    }
}
