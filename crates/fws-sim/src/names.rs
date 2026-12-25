//! Noms générés, marqués comme tels. Listes fixes : même graine, mêmes noms.

use fws_rng::Stream;

const FIRST: &[&str] = &[
    "Adrien",
    "Alexis",
    "Antoine",
    "Arthur",
    "Bastien",
    "Benoît",
    "Camille",
    "Cédric",
    "Clément",
    "Damien",
    "Dorian",
    "Édouard",
    "Élias",
    "Émile",
    "Enzo",
    "Étienne",
    "Fabien",
    "Félix",
    "Florian",
    "Gabriel",
    "Gaël",
    "Hugo",
    "Ilan",
    "Jules",
    "Julien",
    "Kélian",
    "Léandre",
    "Léo",
    "Lilian",
    "Loïc",
    "Louis",
    "Lucas",
    "Malo",
    "Marius",
    "Mathis",
    "Maxence",
    "Nathan",
    "Noé",
    "Octave",
    "Paul",
    "Quentin",
    "Raphaël",
    "Rémi",
    "Sacha",
    "Samuel",
    "Simon",
    "Théo",
    "Timothée",
    "Tristan",
    "Valentin",
    "Victor",
    "Yanis",
    "Yohan",
    "Zacharie",
    "Aurèle",
    "Côme",
    "Gaspard",
    "Lazare",
    "Sylvain",
    "Thibault",
];
const LAST_A: &[&str] = &[
    "Val", "Mont", "Ros", "Bel", "Cor", "Dar", "Fer", "Gal", "Lor", "Mar", "Nor", "Ser", "Tal",
    "Ver", "Aur", "Bris", "Cal", "Dor", "Lav", "Mir",
];
const LAST_B: &[&str] = &[
    "ier", "and", "ais", "eau", "ot", "elle", "ignac", "ard", "ens", "ville", "oux", "enne", "ez",
    "on", "ac", "in", "et", "ière", "al", "ès",
];
const CITY_A: &[&str] = &[
    "Aure", "Bel", "Cler", "Dor", "Esté", "Fon", "Gal", "Hau", "Ise", "Lune", "Mer", "Noc", "Orme",
    "Pré", "Roche", "Sol", "Ter", "Ul", "Ver", "Ys",
];
const CITY_B: &[&str] = &[
    "mont", "rive", "val", "lys", "bourg", "port", "ville", "court", "champ", "mar", "fort", "nac",
    "lieu", "sac", "brune", "vane", "lac", "terre", "gny", "sel",
];
const CLUB_PREFIX: &[&str] = &[
    "FC",
    "AS",
    "Olympique",
    "Racing",
    "Union",
    "Sporting",
    "Stade",
    "Athletic",
    "Entente",
    "US",
];
const COLORS: &[&str] = &[
    "Rouge et blanc",
    "Bleu et blanc",
    "Vert et blanc",
    "Noir et blanc",
    "Jaune et bleu",
    "Bordeaux et ciel",
    "Orange et noir",
    "Violet et or",
    "Gris et rouge",
    "Bleu et or",
];

fn pick<'a>(s: &mut Stream, list: &[&'a str]) -> &'a str {
    list[s.below(list.len() as u64) as usize]
}

pub fn person(s: &mut Stream) -> String {
    format!("{} {}{}", pick(s, FIRST), pick(s, LAST_A), pick(s, LAST_B))
}

pub fn city(s: &mut Stream) -> String {
    format!("{}{}", pick(s, CITY_A), pick(s, CITY_B))
}

pub fn club_name(s: &mut Stream, city: &str) -> String {
    format!("{} {}", pick(s, CLUB_PREFIX), city)
}

pub fn colors(s: &mut Stream) -> String {
    pick(s, COLORS).to_string()
}
