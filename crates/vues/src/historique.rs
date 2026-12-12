//! Page Historique : journal des événements, du plus récent au plus ancien.

use regles::Referentiel;

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct PageHistorique {
    /// Opérations annulées, qui peuvent être rétablies (la plus récente d'abord).
    pub annulees: Vec<LigneJournal>,
    /// Opérations actives, la plus récente d'abord.
    pub journal: Vec<LigneJournal>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct LigneJournal {
    pub numero: u64,
    pub jour: u32,
    /// « mercantdi 31 Abadius 4712 AR »
    pub date: String,
    pub texte: String,
}

pub fn page_historique(c: &mut campagne::Campagne, r: &Referentiel) -> PageHistorique {
    let annulees: Vec<_> = c.journal[c.curseur..].iter().rev().cloned().collect();
    let actives: Vec<_> = c.historique().cloned().collect();
    let cal = c.calendrier.clone();
    let mut ligne = |e: &campagne::evenements::Entree| LigneJournal {
        numero: e.numero,
        jour: e.jour,
        date: cal.libelle(e.jour),
        texte: c.decrire(&e.evenement, r),
    };
    PageHistorique {
        annulees: annulees.iter().map(&mut ligne).collect(),
        journal: actives.iter().map(&mut ligne).collect(),
    }
}

/// Résumé de séance en Markdown : les opérations faites entre deux jours de campagne (inclus),
/// regroupées par jour, dans l'ordre. Les notes elles-mêmes sont laissées de côté. Prêt à être
/// copié ou enregistré comme note de session.
pub fn resume_periode(c: &mut campagne::Campagne, r: &Referentiel, du: u32, au: u32) -> String {
    let (du, au) = (du.min(au), du.max(au));
    let cal = c.calendrier.clone();
    let mut entrees: Vec<campagne::evenements::Entree> = c
        .historique()
        .filter(|e| e.jour >= du && e.jour <= au && !e.evenement.est_une_note())
        .cloned()
        .collect();
    entrees.reverse(); // ordre chronologique
    let mut texte = format!(
        "# Résumé de séance

Du **{}** (jour {du}) au **{}** (jour {au}) : {} opération(s).
",
        cal.libelle(du),
        cal.libelle(au),
        entrees.len()
    );
    if entrees.is_empty() {
        texte.push_str(
            "
Aucune opération sur cette période.
",
        );
        return texte;
    }
    let mut jour_courant = None;
    for e in &entrees {
        if jour_courant != Some(e.jour) {
            jour_courant = Some(e.jour);
            texte.push_str(&format!(
                "
## Jour {} — {}

",
                e.jour,
                cal.libelle(e.jour)
            ));
        }
        texte.push_str(&format!(
            "- {}
",
            c.decrire(&e.evenement, r)
        ));
    }
    texte
}

#[cfg(test)]
mod tests {
    use super::*;
    use campagne::evenements::Evenement;
    use campagne::Campagne;

    #[test]
    fn journal_et_operations_annulees() {
        let r = regles::referentiel_officiel();
        let mut c = Campagne::nouvelle("Test");
        c.executer(Evenement::JoursAvances { nombre: 2 }, &r)
            .unwrap();
        c.executer(Evenement::JoursAvances { nombre: 1 }, &r)
            .unwrap();
        let p = page_historique(&mut c, &r);
        assert_eq!(p.journal.len(), 2);
        assert!(p.annulees.is_empty());
        assert!(p.journal[0].numero > p.journal[1].numero);
        c.annuler();
        let p = page_historique(&mut c, &r);
        assert_eq!(p.journal.len(), 1);
        assert_eq!(p.annulees.len(), 1);
    }

    #[test]
    fn resume_de_seance_par_jour() {
        let r = regles::referentiel_officiel();
        let mut c = Campagne::nouvelle("Test");
        c.executer(Evenement::JoursAvances { nombre: 2 }, &r)
            .unwrap();
        c.executer(Evenement::JoursAvances { nombre: 1 }, &r)
            .unwrap();
        let tout = resume_periode(&mut c, &r, 0, 10);
        assert!(tout.contains("2 opération(s)"), "{tout}");
        assert_eq!(
            tout.matches(
                "
- "
            )
            .count(),
            2
        );
        assert_eq!(tout.matches("## Jour").count(), 2);
        // bornes inversées acceptées ; période sans opération
        let rien = resume_periode(&mut c, &r, 9, 8);
        assert!(rien.contains("Aucune opération"));
    }
}
