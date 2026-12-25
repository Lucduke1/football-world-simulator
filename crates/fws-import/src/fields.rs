//! Champs du jeu reconnus à l'import, avec leurs libellés alternatifs.
//! Le modèle « Modele_Donnees_Mireva.xlsx » fourni par l'utilisateur sert de référence.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Entity {
    Club,
    Player,
    Stadium,
    Staff,
}

impl Entity {
    pub const ALL: [Entity; 4] = [Entity::Club, Entity::Player, Entity::Stadium, Entity::Staff];
    pub fn label(self) -> &'static str {
        match self {
            Entity::Club => "Clubs",
            Entity::Player => "Joueurs",
            Entity::Stadium => "Stades",
            Entity::Staff => "Personnel",
        }
    }
    /// Mots qui, dans un nom de feuille ou de fichier, désignent cette entité.
    pub fn sheet_words(self) -> &'static [&'static str] {
        match self {
            Entity::Club => &["club", "equipe", "team"],
            Entity::Player => &["joueur", "player", "effectif", "squad"],
            Entity::Stadium => &["stade", "stadium", "enceinte"],
            Entity::Staff => &["personnel", "staff", "entraineur", "coach", "encadrement"],
        }
    }
    pub fn fields(self) -> &'static [Field] {
        match self {
            Entity::Club => CLUB,
            Entity::Player => PLAYER,
            Entity::Stadium => STADIUM,
            Entity::Staff => STAFF,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Field {
    pub key: &'static str,
    pub label: &'static str,
    /// Obligatoire pour qu'une ligne soit importable.
    pub required: bool,
    /// Libellés acceptés, comparés après normalisation (minuscules, sans accents ni espaces).
    pub synonyms: &'static [&'static str],
}

const fn f(
    key: &'static str,
    label: &'static str,
    required: bool,
    synonyms: &'static [&'static str],
) -> Field {
    Field {
        key,
        label,
        required,
        synonyms,
    }
}

pub const CLUB: &[Field] = &[
    f(
        "club_id",
        "Identifiant",
        true,
        &["club_id", "id", "idclub", "identifiant", "code", "codeclub"],
    ),
    f(
        "name",
        "Nom du club",
        false,
        &["nom_club", "nom", "club", "nomduclub", "name", "clubname"],
    ),
    f(
        "division",
        "Division",
        false,
        &[
            "division",
            "div",
            "championnat",
            "ligue",
            "league",
            "niveau",
        ],
    ),
    f(
        "group",
        "Groupe",
        false,
        &["groupe", "group", "poule", "pool"],
    ),
    f(
        "city",
        "Ville",
        false,
        &["ville", "city", "commune", "localite"],
    ),
    f(
        "stadium_name",
        "Stade",
        false,
        &["nom_stade", "stade", "stadium", "enceinte"],
    ),
    f(
        "stadium_capacity",
        "Capacité du stade",
        false,
        &["capacite_stade", "capacite", "capacity", "places", "jauge"],
    ),
    f(
        "honours",
        "Palmarès",
        false,
        &["palmares", "titres", "honours", "trophees"],
    ),
    f(
        "colors",
        "Couleurs",
        false,
        &["couleurs", "colors", "colours"],
    ),
    f(
        "nickname",
        "Surnom",
        false,
        &["surnom", "nickname", "sobriquet"],
    ),
    f(
        "logo_file",
        "Logo",
        false,
        &["logo_fichier", "logo", "blason", "ecusson"],
    ),
    f(
        "notes",
        "Notes",
        false,
        &["notes", "note", "remarques", "commentaire", "commentaires"],
    ),
];

pub const PLAYER: &[Field] = &[
    f(
        "player_id",
        "Identifiant",
        true,
        &["player_id", "id", "idjoueur", "identifiant", "code", "idjoueur", "id_joueur"],
    ),
    f(
        "full_name",
        "Nom complet",
        true,
        &[
            "nom_complet",
            "nom",
            "name",
            "joueur",
            "fullname",
            "nomprenom",
            "prenomnom",
        "nomjoueur", "nom_joueur"],
    ),
    f(
        "birth_date",
        "Date de naissance",
        false,
        &[
            "date_naissance",
            "datenaissance",
            "date_naissance(aaaa-mm-jj)",
            "naissance",
            "birthdate",
            "dob",
            "ne_le",
        ],
    ),
    f(
        "nationality",
        "Nationalité",
        false,
        &["nationalite", "nationality", "pays", "nation"],
    ),
    f(
        "main_position",
        "Poste principal",
        false,
        &["poste_principal", "poste", "position", "postes"],
    ),
    f(
        "second_position",
        "Poste secondaire",
        false,
        &[
            "poste_secondaire",
            "poste2",
            "secondposition",
            "autrespostes",
        "postessecondaires", "postes_secondaires"],
    ),
    f(
        "strong_foot",
        "Pied fort",
        false,
        &["pied_fort", "pied", "foot", "strongfoot", "piedfort"],
    ),
    f(
        "club_id",
        "Club",
        false,
        &[
            "club_id",
            "club_id_mireva",
            "club",
            "idclub",
            "codeclub",
            "equipe",
        ],
    ),
    f(
        "attr_speed",
        "Vitesse",
        false,
        &["vitesse", "speed", "pace", "vit"],
    ),
    f("attr_shooting", "Tir", false, &["tir", "shooting", "sho", "tirplongeon"]),
    f(
        "attr_passing",
        "Passes",
        false,
        &["passes", "passing", "pas"],
    ),
    f(
        "attr_dribbling",
        "Dribbles",
        false,
        &["dribbles", "dribbling", "dri"],
    ),
    f(
        "attr_defending",
        "Défense",
        false,
        &["defense", "defending", "def"],
    ),
    f(
        "attr_physical",
        "Physique",
        false,
        &["physique", "physical", "phy"],
    ),
    f(
        "gen_raw",
        "GEN",
        false,
        &["gen", "note", "overall", "ovr", "general"],
    ),
    f(
        "potential_raw",
        "Potentiel",
        false,
        &["potentiel", "potential", "pot"],
    ),
    f(
        "attributes_raw",
        "Attributs",
        false,
        &[
            "attributs",
            "attributs(formatlibre)",
            "attributes",
            "stats",
            "caracteristiques",
        ],
    ),
    f(
        "portrait_file",
        "Portrait",
        false,
        &["portrait_fichier", "portrait", "photo"],
    ),
    f(
        "notes",
        "Notes",
        false,
        &["notes", "note_libre", "remarques", "commentaire"],
    ),
];

pub const STADIUM: &[Field] = &[
    f(
        "stadium_id",
        "Identifiant",
        true,
        &["stadium_id", "id", "idstade", "identifiant"],
    ),
    f(
        "name",
        "Nom du stade",
        true,
        &["nom_stade", "nom", "stade", "name"],
    ),
    f("city", "Ville", false, &["ville", "city", "commune"]),
    f(
        "capacity",
        "Capacité",
        false,
        &["capacite", "capacity", "places", "jauge"],
    ),
    f(
        "club_id",
        "Club résident",
        false,
        &["club_id", "club", "idclub", "resident"],
    ),
    f(
        "year_built",
        "Année de construction",
        false,
        &[
            "annee_construction",
            "annee",
            "construction",
            "yearbuilt",
            "inauguration",
        ],
    ),
    f(
        "notes",
        "Notes",
        false,
        &["notes", "remarques", "commentaire"],
    ),
];

pub const STAFF: &[Field] = &[
    f(
        "staff_id",
        "Identifiant",
        true,
        &["staff_id", "id", "identifiant", "code", "identraineur", "idpersonnel", "id_entraineur", "id_personnel"],
    ),
    f(
        "full_name",
        "Nom complet",
        true,
        &["nom_complet", "nom", "name", "fullname", "nomentraineur", "nompersonnel"],
    ),
    f("role", "Rôle", false, &["role", "fonction", "poste", "job"]),
    f(
        "birth_date",
        "Date de naissance",
        false,
        &[
            "date_naissance",
            "date_naissance(aaaa-mm-jj)",
            "naissance",
            "birthdate",
        ],
    ),
    f(
        "nationality",
        "Nationalité",
        false,
        &["nationalite", "nationality", "pays"],
    ),
    f(
        "club_id",
        "Club",
        false,
        &["club_id", "club", "idclub", "equipe", "idclub", "id_club"],
    ),
    f(
        "notes",
        "Notes",
        false,
        &["notes", "remarques", "commentaire"],
    ),
];
