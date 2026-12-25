//! Import des données de départ (§101, §121 ; dossier, sections 7 et 8).
//!
//! Étapes : lecture du fichier → détection des feuilles et des en-têtes → proposition de
//! correspondance entre colonnes et champs du jeu → analyse de chaque ligne → rapport.
//! Ce crate ne touche jamais à la base : l'écriture, transactionnelle et confirmée, est dans `fws-store`.
//! Aucune valeur n'est inventée : un champ vide reste vide, une valeur illisible est signalée.
//! Aucune macro ni formule n'est exécutée : seules les valeurs des cellules sont lues.

pub mod fields;
pub mod mapping;
pub mod read;
pub mod validate;

pub use fields::{Entity, Field};
pub use mapping::{propose, ColumnMapping};
pub use read::{read_file, Sheet, SourceFile};
pub use validate::{
    analyse, Analysis, ClubRecord, Issue, PlayerRecord, Report, Severity, StadiumRecord,
    StaffRecord,
};
