//! Proposition de correspondance entre les colonnes reçues et les champs du jeu.
//! C'est une proposition : l'utilisateur la confirme ou la corrige avant tout import.

use crate::fields::Entity;
use crate::read::Sheet;
use fws_rules::pyramid::normalize;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColumnMapping {
    pub entity: Entity,
    /// Pour chaque colonne du fichier, la clé du champ du jeu, ou `None` si la colonne est ignorée.
    pub columns: Vec<Option<String>>,
}

fn field_for(entity: Entity, header: &str) -> Option<&'static str> {
    let h = normalize(header);
    if h.is_empty() {
        return None;
    }
    // Correspondance exacte d'abord, puis préfixe (« date_naissance (AAAA-MM-JJ) » → date_naissance).
    let exact = entity
        .fields()
        .iter()
        .find(|f| f.synonyms.iter().any(|s| normalize(s) == h));
    let prefix = || {
        entity.fields().iter().find(|f| {
            f.synonyms.iter().any(|s| {
                let s = normalize(s);
                s.len() >= 4 && h.starts_with(&s)
            })
        })
    };
    exact.or_else(prefix).map(|f| f.key)
}

/// Score d'une feuille pour une entité : mots du nom de feuille et colonnes reconnues.
fn score(entity: Entity, sheet: &Sheet) -> i32 {
    let name = normalize(&sheet.name);
    let by_name = if entity.sheet_words().iter().any(|w| name.contains(w)) {
        10
    } else {
        0
    };
    let id_key = entity.fields()[0].key;
    let cols: Vec<_> = sheet
        .headers
        .iter()
        .filter_map(|h| field_for(entity, h))
        .collect();
    let has_specific_id = sheet
        .headers
        .iter()
        .any(|h| normalize(h) == normalize(id_key));
    by_name + cols.len() as i32 + if has_specific_id { 5 } else { 0 }
}

/// Devine l'entité d'une feuille et propose la correspondance de ses colonnes.
/// Une feuille sans au moins une colonne d'identifiant reconnue n'est pas proposée (feuille « Lisez-moi », etc.).
pub fn propose(sheet: &Sheet) -> Option<ColumnMapping> {
    let entity = Entity::ALL
        .into_iter()
        .max_by_key(|e| (score(*e, sheet), std::cmp::Reverse(*e)))?;
    let mut used = std::collections::BTreeSet::new();
    let columns: Vec<Option<String>> = sheet
        .headers
        .iter()
        .map(|h| {
            field_for(entity, h)
                .filter(|k| used.insert(*k))
                .map(String::from)
        })
        .collect();
    let id_key = entity.fields()[0].key;
    if !columns.iter().any(|c| c.as_deref() == Some(id_key)) {
        return None;
    }
    Some(ColumnMapping { entity, columns })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet(name: &str, headers: &[&str]) -> Sheet {
        Sheet {
            name: name.into(),
            header_row: 1,
            headers: headers.iter().map(|s| s.to_string()).collect(),
            rows: vec![],
        }
    }

    #[test]
    fn the_users_template_is_recognised_column_by_column() {
        let s = sheet(
            "Joueurs",
            &[
                "player_id",
                "nom_complet",
                "date_naissance (AAAA-MM-JJ)",
                "nationalite",
                "poste_principal",
                "poste_secondaire",
                "pied_fort",
                "club_id",
                "GEN",
                "potentiel",
                "attributs (format libre)",
                "portrait_fichier",
                "notes",
            ],
        );
        let m = propose(&s).unwrap();
        assert_eq!(m.entity, Entity::Player);
        assert!(m.columns.iter().all(|c| c.is_some()), "{m:?}");
        assert_eq!(m.columns[2].as_deref(), Some("birth_date"));
        assert_eq!(m.columns[10].as_deref(), Some("attributes_raw"));
    }

    #[test]
    fn messy_headers_are_still_understood() {
        let s = sheet(
            "Feuil1",
            &[
                "Code",
                "Nom du club",
                "Poule",
                "Championnat",
                "Capacité",
                "Colonne inconnue",
            ],
        );
        let m = propose(&s).unwrap();
        assert_eq!(m.entity, Entity::Club);
        assert_eq!(
            m.columns,
            vec![
                Some("club_id".into()),
                Some("name".into()),
                Some("group".into()),
                Some("division".into()),
                Some("stadium_capacity".into()),
                None
            ]
        );
    }

    #[test]
    fn a_readme_sheet_is_not_proposed() {
        assert!(propose(&sheet("Lisez-moi", &["MODÈLE DE DONNÉES INITIALES", "x"])).is_none());
    }
}
