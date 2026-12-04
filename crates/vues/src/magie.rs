//! Arbitre de magie : contresort, dissipation de la magie et résistance à la magie, d'après le
//! Manuel des joueurs (VF). Le résultat du d20 est saisi (dé physique ou virtuel) ; ce module ne
//! fait que les comparaisons écrites dans le livre et dit d'où vient chaque règle.
//!
//! Lectures relevées le 04/12/2026 (statut « lecture à valider », voir
//! `docs/POINTS_A_CONFIRMER_SORTS.md`, points M1 à M4) :
//! - Contresort (p. 207-208) : préparer son action ; identifier le sort adverse par un test d'Art
//!   de la magie DD 15 + niveau du sort (action libre) ; lancer le même sort : les deux s'annulent
//!   si la cible est à portée. La métamagie ne compte pas.
//! - Dissipation de la magie (p. 287-288) : test de dissipation = 1d20 + niveau de lanceur de sorts,
//!   contre DD 11 + niveau de lanceur de sorts de l'effet ; en dissipation ciblée, les effets sont
//!   essayés du plus haut au plus bas niveau de lanceur, et le premier battu prend fin. Réussite
//!   automatique contre ses propres sorts. En contresort, la réussite n'est pas automatique : il faut
//!   réussir ce test. Dissipation suprême en contresort : +4 au test.
//! - Résistance à la magie (p. 12 et 217) : le lanceur fait un test de niveau de lanceur de sorts
//!   dont le DD est la RM de la cible ; ne s'applique en général qu'aux sorts qui la ciblent
//!   directement. Formule du test (1d20 + niveau de lanceur de sorts) déduite des p. 207 et 287.

pub const SOURCE_CONTRESORT: &str = "Manuel des joueurs, p. 207-208";
pub const SOURCE_DISSIPATION: &str = "Manuel des joueurs, p. 287-288 (Dissipation de la magie)";
pub const SOURCE_RM: &str = "Manuel des joueurs, p. 12 et 217 (lecture à valider : M4)";

/// Une ligne d'explication du calcul, à afficher telle quelle.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct ResultatMagie {
    pub reussi: bool,
    pub total: i32,
    pub dd: i32,
    /// Pour une dissipation ciblée : l'effet dissipé (son nom), s'il y en a un.
    pub effet_dissipe: Option<String>,
    pub explication: Vec<String>,
    pub source: String,
}

/// DD du test d'Art de la magie pour identifier le sort adverse (p. 207).
pub fn dd_identification(niveau_sort: u32) -> i32 {
    15 + niveau_sort as i32
}

/// Identification du sort à contrer : test d'Art de la magie (total déjà calculé par le joueur).
pub fn identifier_sort(total_art_de_la_magie: i32, niveau_sort: u32) -> ResultatMagie {
    let dd = dd_identification(niveau_sort);
    let reussi = total_art_de_la_magie >= dd;
    ResultatMagie {
        reussi,
        total: total_art_de_la_magie,
        dd,
        effet_dissipe: None,
        explication: vec![
            format!("Art de la magie {total_art_de_la_magie} contre DD 15 + niveau du sort ({niveau_sort}) = {dd}."),
            if reussi {
                "Sort identifié : lancer le même sort le contre (les deux s'annulent si la cible est à portée).".into()
            } else {
                "Sort non identifié : impossible de le contrer (sauf par dissipation de la magie).".into()
            },
        ],
        source: SOURCE_CONTRESORT.into(),
    }
}

/// DD pour dissiper un effet : 11 + son niveau de lanceur de sorts (p. 287).
pub fn dd_dissipation(nls_effet: u32) -> i32 {
    11 + nls_effet as i32
}

/// Total d'un test de dissipation : d20 + niveau de lanceur de sorts + bonus (+4 pour une
/// dissipation suprême en contresort).
pub fn total_dissipation(d20: u32, nls: u32, bonus: i32) -> i32 {
    d20 as i32 + nls as i32 + bonus
}

/// Dissipation ciblée : les effets (nom, niveau de lanceur de sorts) sont essayés du plus haut au
/// plus bas niveau de lanceur ; le premier dont le DD est atteint prend fin.
pub fn dissipation_ciblee(d20: u32, nls: u32, effets: &[(String, u32)]) -> ResultatMagie {
    let total = total_dissipation(d20, nls, 0);
    let mut ordre: Vec<&(String, u32)> = effets.iter().collect();
    ordre.sort_by_key(|e| std::cmp::Reverse(e.1));
    let mut explication = vec![format!(
        "Test de dissipation : d20 ({d20}) + NLS ({nls}) = {total}."
    )];
    let mut dissipe = None;
    let mut dd_retenu = 0;
    for (nom, n) in ordre {
        let dd = dd_dissipation(*n);
        if total >= dd {
            explication.push(format!("{nom} (NLS {n}, DD {dd}) : dissipé."));
            dissipe = Some(nom.clone());
            dd_retenu = dd;
            break;
        }
        explication.push(format!("{nom} (NLS {n}, DD {dd}) : résiste."));
        dd_retenu = dd;
    }
    if effets.is_empty() {
        explication.push("Aucun effet indiqué.".into());
    }
    ResultatMagie {
        reussi: dissipe.is_some(),
        total,
        dd: dd_retenu,
        effet_dissipe: dissipe,
        explication,
        source: SOURCE_DISSIPATION.into(),
    }
}

/// Contresort par dissipation de la magie (ou suprême : `supreme` donne +4) contre un lanceur dont
/// on connaît le niveau de lanceur de sorts.
pub fn contresort_par_dissipation(
    d20: u32,
    nls: u32,
    nls_adverse: u32,
    supreme: bool,
) -> ResultatMagie {
    let bonus = if supreme { 4 } else { 0 };
    let total = total_dissipation(d20, nls, bonus);
    let dd = dd_dissipation(nls_adverse);
    let reussi = total >= dd;
    let mut explication = vec![format!(
        "Test de dissipation : d20 ({d20}) + NLS ({nls}){} = {total}, contre DD 11 + NLS adverse ({nls_adverse}) = {dd}.",
        if supreme { " + 4 (dissipation suprême)" } else { "" }
    )];
    explication.push(if reussi {
        "Sort adverse contré.".into()
    } else {
        "Échec : le sort adverse est lancé normalement.".into()
    });
    ResultatMagie {
        reussi,
        total,
        dd,
        effet_dissipe: None,
        explication,
        source: SOURCE_DISSIPATION.into(),
    }
}

/// Résistance à la magie : test de niveau de lanceur de sorts (d20 + NLS) contre la RM de la cible.
pub fn test_resistance_magie(d20: u32, nls: u32, rm: u32) -> ResultatMagie {
    let total = d20 as i32 + nls as i32;
    let dd = rm as i32;
    let reussi = total >= dd;
    ResultatMagie {
        reussi,
        total,
        dd,
        effet_dissipe: None,
        explication: vec![
            format!("Test de niveau de lanceur : d20 ({d20}) + NLS ({nls}) = {total}, contre RM {rm}."),
            if reussi {
                "La résistance à la magie est vaincue : le sort agit normalement.".into()
            } else {
                "La résistance à la magie l'emporte : le sort n'affecte pas cette cible.".into()
            },
            "Rappel : la RM ne s'applique en général qu'aux sorts qui ciblent directement la créature (p. 217)."
                .into(),
        ],
        source: SOURCE_RM.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exemple_du_livre_peau_de_pierre_et_vol() {
        // p. 287 : NLS 7, peau de pierre (NLS 12) et vol (NLS 6), résultat 19 : le vol est dissipé.
        let effets = vec![("Peau de pierre".to_string(), 12), ("Vol".to_string(), 6)];
        let r = dissipation_ciblee(12, 7, &effets);
        assert_eq!(r.total, 19);
        assert_eq!(r.effet_dissipe.as_deref(), Some("Vol"));
        // 23 ou plus : la peau de pierre part, le vol reste
        let r = dissipation_ciblee(16, 7, &effets);
        assert_eq!(r.effet_dissipe.as_deref(), Some("Peau de pierre"));
        // moins de 17 (DD du vol) : rien
        let r = dissipation_ciblee(8, 7, &effets);
        assert!(!r.reussi);
        assert_eq!(r.effet_dissipe, None);
    }

    #[test]
    fn identification_dd_15_plus_niveau() {
        assert_eq!(dd_identification(3), 18);
        assert!(identifier_sort(18, 3).reussi);
        assert!(!identifier_sort(17, 3).reussi);
    }

    #[test]
    fn contresort_par_dissipation_supreme_ajoute_4() {
        assert!(!contresort_par_dissipation(5, 8, 9, false).reussi); // 13 < 20
        assert!(contresort_par_dissipation(8, 8, 9, true).reussi); // 20 >= 20
        assert_eq!(contresort_par_dissipation(8, 8, 9, true).dd, 20);
    }

    #[test]
    fn resistance_a_la_magie() {
        assert!(test_resistance_magie(10, 8, 18).reussi);
        assert!(!test_resistance_magie(9, 8, 18).reussi);
        assert!(test_resistance_magie(1, 1, 2).reussi);
    }
}
