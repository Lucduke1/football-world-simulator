//! Lecture brute des fichiers. Formats : .xlsx .xlsm .xls .ods (classeurs), .csv .tsv .txt (texte
//! délimité, séparateur détecté), .json (tableau d'objets, ou objet de tableaux par feuille).

use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::Path;

/// Feuille brute : son nom et ses cellules, ligne par ligne.
type Grid = (String, Vec<Vec<String>>);

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Sheet {
    pub name: String,
    /// Numéro de ligne (à partir de 1, comme dans le tableur) de la ligne d'en-têtes.
    pub header_row: usize,
    pub headers: Vec<String>,
    /// Lignes de données : (numéro de ligne dans le fichier, cellules).
    pub rows: Vec<(usize, Vec<String>)>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SourceFile {
    pub file_name: String,
    pub sha256: String,
    pub bytes: u64,
    pub sheets: Vec<Sheet>,
}

pub fn read_file(path: &Path) -> Result<SourceFile, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("lecture impossible : {e}"))?;
    if bytes.len() > 64 * 1024 * 1024 {
        return Err("fichier de plus de 64 Mo refusé".into());
    }
    let sha256 = Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let grids: Vec<Grid> = match ext.as_str() {
        "xlsx" | "xlsm" | "xls" | "xlsb" | "ods" => read_workbook(path)?,
        "csv" | "tsv" | "txt" => vec![(stem(path), read_delimited(&bytes)?)],
        "json" => read_json(&bytes, &stem(path))?,
        other => {
            return Err(format!(
                "format « .{other} » non pris en charge (xlsx, xls, ods, csv, tsv, txt, json)"
            ))
        }
    };
    let sheets = grids
        .into_iter()
        .filter_map(|(name, grid)| to_sheet(name, grid))
        .collect();
    Ok(SourceFile {
        file_name,
        sha256,
        bytes: bytes.len() as u64,
        sheets,
    })
}

fn stem(path: &Path) -> String {
    path.file_stem()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn clean(s: &str) -> String {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
        .to_string()
}

/// La ligne d'en-têtes est la première ligne qui a au moins deux cellules remplies (à défaut, la
/// première ligne non vide). Une feuille entièrement vide est omise ; une feuille de texte
/// (« Lisez-moi ») est gardée pour que le rapport la montre comme ignorée.
fn to_sheet(name: String, grid: Vec<Vec<String>>) -> Option<Sheet> {
    let h = grid
        .iter()
        .position(|r| r.iter().filter(|c| !c.is_empty()).count() >= 2)
        .or_else(|| grid.iter().position(|r| r.iter().any(|c| !c.is_empty())))?;
    let headers: Vec<String> = grid[h].clone();
    let width = headers.len();
    let rows = grid
        .into_iter()
        .enumerate()
        .skip(h + 1)
        .filter(|(_, r)| r.iter().any(|c| !c.is_empty()))
        .map(|(i, mut r)| {
            r.resize(width.max(r.len()), String::new());
            (i + 1, r)
        })
        .collect();
    Some(Sheet {
        name,
        header_row: h + 1,
        headers,
        rows,
    })
}

fn read_workbook(path: &Path) -> Result<Vec<Grid>, String> {
    use calamine::{open_workbook_auto, Data, Reader};
    let mut wb = open_workbook_auto(path).map_err(|e| format!("classeur illisible : {e}"))?;
    let names = wb.sheet_names().to_vec();
    let mut out = vec![];
    for name in names {
        let range = wb
            .worksheet_range(&name)
            .map_err(|e| format!("feuille « {name} » illisible : {e}"))?;
        let (r0, c0) = range.start().unwrap_or((0, 0));
        let mut grid: Vec<Vec<String>> = vec![vec![]; r0 as usize];
        for row in range.rows() {
            let mut cells = vec![String::new(); c0 as usize];
            cells.extend(row.iter().map(|d| {
                match d {
                    Data::Empty => String::new(),
                    Data::String(s) => clean(s),
                    Data::Float(f) if f.fract() == 0.0 && f.abs() < 1e15 => {
                        format!("{}", *f as i64)
                    }
                    Data::Float(f) => format!("{f}"),
                    Data::Int(i) => i.to_string(),
                    Data::Bool(b) => b.to_string(),
                    // Date Excel : nombre de jours depuis le 1899-12-30 (le 1970-01-01 est le jour 25 569).
                    Data::DateTime(dt) => {
                        fws_core::CivilDate::from_unix_days(dt.as_f64().floor() as i64 - 25_569)
                            .to_string()
                    }
                    Data::DateTimeIso(s) => s.chars().take(10).collect(),
                    Data::DurationIso(s) => s.clone(),
                    Data::Error(e) => format!("#ERREUR:{e:?}"),
                }
            }));
            grid.push(cells);
        }
        out.push((name, grid));
    }
    Ok(out)
}

/// UTF-8 (avec ou sans BOM), sinon Windows-1252, fréquent pour les exports Excel français.
fn decode(bytes: &[u8]) -> String {
    let b = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    match std::str::from_utf8(b) {
        Ok(s) => s.to_string(),
        Err(_) => b.iter().map(|&c| windows_1252(c)).collect(),
    }
}

fn windows_1252(c: u8) -> char {
    const HIGH: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž',
        '\u{8f}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}',
        'ž', 'Ÿ',
    ];
    match c {
        0x80..=0x9F => HIGH[(c - 0x80) as usize],
        _ => c as char,
    }
}

fn read_delimited(bytes: &[u8]) -> Result<Vec<Vec<String>>, String> {
    let text = decode(bytes);
    // Séparateur : celui qui apparaît le plus sur les 20 premières lignes non vides.
    let sample: Vec<&str> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .take(20)
        .collect();
    #[allow(clippy::byte_char_slices)]
    let delim = [b';', b'\t', b',', b'|']
        .into_iter()
        .max_by_key(|d| {
            (
                sample
                    .iter()
                    .map(|l| l.matches(*d as char).count())
                    .max()
                    .unwrap_or(0),
                std::cmp::Reverse(*d),
            )
        })
        .unwrap_or(b',');
    // Chaque ligne du fichier est lue à part : les numéros de ligne du rapport sont exactement
    // ceux du fichier, lignes vides comprises. (Une cellule sur plusieurs lignes n'est pas prise en charge.)
    let mut grid: Vec<Vec<String>> = vec![];
    for line in text.lines() {
        if line.trim().is_empty() {
            grid.push(vec![]);
            continue;
        }
        let mut rdr = csv::ReaderBuilder::new()
            .delimiter(delim)
            .has_headers(false)
            .flexible(true)
            .from_reader(line.as_bytes());
        let rec = rdr
            .records()
            .next()
            .transpose()
            .map_err(|e| format!("texte illisible ligne {} : {e}", grid.len() + 1))?;
        grid.push(
            rec.map(|r| r.iter().map(clean).collect())
                .unwrap_or_default(),
        );
    }
    Ok(grid)
}

fn json_cell(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::Null => String::new(),
        serde_json::Value::String(s) => clean(s),
        other => other.to_string(),
    }
}

fn objects_to_grid(arr: &[serde_json::Value]) -> Vec<Vec<String>> {
    let mut headers: Vec<String> = vec![];
    for o in arr.iter().filter_map(|v| v.as_object()) {
        for k in o.keys() {
            if !headers.contains(k) {
                headers.push(k.clone());
            }
        }
    }
    let mut grid = vec![headers.clone()];
    for o in arr.iter().filter_map(|v| v.as_object()) {
        grid.push(
            headers
                .iter()
                .map(|h| o.get(h).map(json_cell).unwrap_or_default())
                .collect(),
        );
    }
    grid
}

fn read_json(bytes: &[u8], default_name: &str) -> Result<Vec<Grid>, String> {
    let v: serde_json::Value =
        serde_json::from_str(&decode(bytes)).map_err(|e| format!("JSON illisible : {e}"))?;
    match v {
        serde_json::Value::Array(a) => Ok(vec![(default_name.to_string(), objects_to_grid(&a))]),
        serde_json::Value::Object(o) => Ok(o
            .into_iter()
            .filter_map(|(k, v)| v.as_array().map(|a| (k, objects_to_grid(a))))
            .collect()),
        _ => Err(
            "JSON attendu : un tableau d'objets, ou un objet dont chaque clé contient un tableau"
                .into(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delimiter_is_detected_and_windows_1252_is_decoded() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("clubs.csv");
        // « Régional » en Windows-1252 : é = 0xE9 ; séparateur « ; » comme un export Excel français.
        std::fs::write(&p, b"club_id;nom_club;division\r\nMIR-1;Imp\xe9rial;R\xe9gional\r\n\r\nMIR-2;Origin;National\r\n").unwrap();
        let f = read_file(&p).unwrap();
        let s = &f.sheets[0];
        assert_eq!(s.headers, vec!["club_id", "nom_club", "division"]);
        assert_eq!(
            s.rows,
            vec![
                (
                    2,
                    vec!["MIR-1".into(), "Impérial".into(), "Régional".into()]
                ),
                (4, vec!["MIR-2".into(), "Origin".into(), "National".into()])
            ]
        );
        assert_eq!(f.sha256.len(), 64);
    }

    #[test]
    fn header_row_is_found_below_a_title() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("joueurs.txt");
        std::fs::write(
            &p,
            "Liste des joueurs\n\nplayer_id\tnom_complet\nP1\tAlexandre Genestet\n",
        )
        .unwrap();
        let s = &read_file(&p).unwrap().sheets[0];
        assert_eq!((s.header_row, s.rows[0].0), (3, 4));
    }

    #[test]
    fn json_object_of_arrays_gives_one_sheet_per_key() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("data.json");
        std::fs::write(&p, r#"{"Clubs":[{"club_id":"A","nom_club":"Impérial","capacite_stade":12000}],"Joueurs":[{"player_id":"P","nom_complet":"X","club_id":null}]}"#).unwrap();
        let f = read_file(&p).unwrap();
        assert_eq!(f.sheets.len(), 2);
        let clubs = f.sheets.iter().find(|s| s.name == "Clubs").unwrap();
        assert_eq!(clubs.rows[0].1, vec!["A", "Impérial", "12000"]);
    }

    #[test]
    fn unknown_format_is_refused() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("x.docm");
        std::fs::write(&p, b"x").unwrap();
        assert!(read_file(&p).unwrap_err().contains("non pris en charge"));
    }
}
