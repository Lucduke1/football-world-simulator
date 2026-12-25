//! Dossiers d'enquête de la MFA (V0.10) : pièces à étudier, analyse argumentée, décision du Directeur, conséquences.
//! L'analyse est un moteur de règles interne (aucun service extérieur) : elle recoupe les pièces, signale les risques
//! et les contradictions, mais ne connaît pas la vérité et ne tranche jamais.

use crate::model::*;
use crate::params;
use crate::world::World;
use fws_core::{Money, WorldDay};
use fws_rng::WorldSeed;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Piece {
    pub id: u32,
    /// « document », « témoignage » ou « preuve ».
    pub kind: String,
    pub title: String,
    pub source: String,
    pub text: String,
    pub day: i64,
    pub read: bool,
    /// Ce que la pièce affirme sur le point central du dossier.
    pub claim: String,
    /// Fiabilité estimée de la source (0–100).
    pub reliability: u8,
    /// Va dans le sens d'une faute (1), la contredit (-1), neutre (0).
    pub lean: i8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Case {
    pub id: u32,
    pub club_uid: String,
    pub club: String,
    pub kind: String,
    pub subject: String,
    /// Question centrale sur laquelle les versions sont comparées.
    pub question: String,
    pub opened_day: i64,
    pub pieces: Vec<Piece>,
    /// Acte d'enquête en cours : (action, jour du résultat).
    pub waiting: Option<(String, i64)>,
    pub done: Vec<String>,
    pub log: Vec<(i64, String)>,
    pub amount: i64,
    pub severity: u8,
    /// Vérité du dossier, jamais transmise à l'interface.
    pub guilty: bool,
    pub decision: Option<String>,
    pub decided_day: i64,
    pub outcome: Option<String>,
    /// Suite programmée de la décision : (jour, type).
    pub followup: Option<(i64, String)>,
    /// Sanction appliquée : saison, points, amende (centimes), jours d'interdiction, licence retirée.
    pub sanction: Option<(i32, i32, i64, i64, bool)>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Risk {
    pub domain: &'static str,
    /// 0 faible, 1 modéré, 2 élevé.
    pub level: u8,
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Analysis {
    pub risk: u8,
    pub risk_label: &'static str,
    pub summary: String,
    pub suspicious: Vec<String>,
    pub inconsistencies: Vec<String>,
    pub gaps: Vec<String>,
    pub risks: Vec<Risk>,
    /// Conséquences possibles de chaque décision.
    pub consequences: Vec<(String, String)>,
}

struct T {
    kind: &'static str,
    subject: &'static str,
    question: &'static str,
    /// Version à charge, variante contradictoire, version du club, version modifiée du club.
    v: [&'static str; 4],
    report: &'static str,
    witness: &'static str,
    record: &'static str,
    deep: [&'static str; 2],
    severity: u8,
}

const TYPES: [T; 7] = [
    T { kind: "Finances", subject: "Comptes présentés à la MFA", question: "Qui a versé la somme de {m} inscrite en « partenariat » ?",
        v: ["une société liée au dirigeant du club", "un partenaire dissous depuis deux ans", "un partenaire commercial indépendant", "un prêt familial oublié dans l'annexe"],
        report: "Le contrôle annuel relève un versement de {m} de {club}, comptabilisé en recette de partenariat sans contrat joint.",
        witness: "Un ancien comptable affirme avoir enregistré l'opération à la demande de la direction.",
        record: "Le relevé bancaire confirme un virement de {m}, mais l'intitulé du donneur d'ordre est tronqué.",
        deep: ["Registre du commerce : identité du bénéficiaire effectif", "Audit indépendant des comptes"], severity: 2 },
    T { kind: "Transferts", subject: "Commission versée lors d'un transfert", question: "À qui la commission de {m} a-t-elle été payée ?",
        v: ["un intermédiaire sans licence", "un proche du joueur", "un agent licencié", "un cabinet d'avocats"],
        report: "La chambre des transferts signale une commission de {m} payée par {club} sans déclaration préalable.",
        witness: "Un agent concurrent dit avoir vu l'intermédiaire négocier dans les locaux du club.",
        record: "La facture existe, datée du lendemain de la signature ; le numéro de licence est illisible.",
        deep: ["Vérification du registre des agents", "Courriels de négociation"], severity: 1 },
    T { kind: "Intégrité", subject: "Soupçon d'arrangement de match", question: "Que contenait la rencontre organisée la veille du match ?",
        v: ["une demande de lever le pied contre {m}", "un simple échange sur les primes", "un dîner privé sans lien avec le match", "une réunion sur un futur transfert"],
        report: "Un opérateur de paris signale des mises inhabituelles sur un match de {club}, la veille du coup d'envoi.",
        witness: "Un employé d'hôtel rapporte une rencontre entre un joueur et un inconnu.",
        record: "Les images de l'hôtel montrent la rencontre, sans le son, sur onze minutes.",
        deep: ["Analyse des flux de paris", "Relevés téléphoniques obtenus par la justice"], severity: 3 },
    T { kind: "Sécurité", subject: "Incidents dans les tribunes", question: "Combien de stadiers étaient réellement présents ?",
        v: ["la moitié de l'effectif obligatoire", "les deux tiers de l'effectif obligatoire", "l'effectif obligatoire complet", "l'effectif complet, avec des bénévoles"],
        report: "Le délégué du match signale un envahissement de terrain au stade de {club} et un dispositif jugé insuffisant.",
        witness: "Un stadier affirme avoir été affecté seul à deux portes.",
        record: "La feuille de présence compte tous les noms, mais plusieurs signatures se ressemblent.",
        deep: ["Contrats et bulletins de paie des stadiers", "Vidéosurveillance des accès"], severity: 1 },
    T { kind: "Mineurs", subject: "Recrutement d'un joueur mineur", question: "Quand la famille a-t-elle donné son accord ?",
        v: ["après l'arrivée du joueur au centre", "le jour même de l'arrivée", "deux mois avant l'arrivée", "par téléphone avant l'arrivée"],
        report: "Une association signale l'arrivée au centre de {club} d'un joueur de 14 ans sans dossier complet.",
        witness: "Un ancien éducateur dit que les papiers ont été régularisés plus tard.",
        record: "L'autorisation parentale est au dossier, sans cachet de réception.",
        deep: ["Dossier scolaire et billets de voyage", "Déclaration écrite de la famille"], severity: 2 },
    T { kind: "Dopage", subject: "Contrôle antidopage anormal", question: "D'où vient la substance détectée ?",
        v: ["un produit fourni par le staff du club", "un complément acheté par le joueur", "un traitement médical déclaré", "un traitement déclaré après le contrôle"],
        report: "Le laboratoire signale un résultat anormal pour un joueur de {club}. L'échantillon B n'est pas encore analysé.",
        witness: "Un préparateur physique licencié parle de flacons sans étiquette.",
        record: "L'ordonnance présentée porte une date difficile à lire.",
        deep: ["Analyse de l'échantillon B", "Inventaire de la pharmacie du club"], severity: 3 },
    T { kind: "Gouvernance", subject: "Double présidence dissimulée", question: "Qui prend les décisions sportives du club ?",
        v: ["le dirigeant d'un club concurrent", "un conseiller non déclaré", "le président déclaré à la MFA", "un comité consultatif"],
        report: "Un signalement anonyme affirme que {club} est piloté par une personne déjà en fonction ailleurs.",
        witness: "Une ancienne secrétaire dit avoir reçu des consignes extérieures.",
        record: "Les procès-verbaux du conseil sont signés par le président, sauf deux séances sans signature.",
        deep: ["Pouvoirs bancaires et signatures", "Agenda et messagerie de la direction"], severity: 2 },
];

pub const ACTIONS: [(&str, &str, i64); 3] = [("approfondir", "Enquête approfondie", 14), ("informations", "Demande d'informations complémentaires", 7), ("convoquer", "Convocation du club", 5)];

fn piece(c: &mut Case, day: i64, kind: &str, title: &str, source: &str, text: String, claim: &str, reliability: u8, lean: i8) {
    let id = c.pieces.len() as u32 + 1;
    c.pieces.push(Piece { id, kind: kind.into(), title: title.into(), source: source.into(), text, day, read: false, claim: claim.into(), reliability, lean });
}

impl World {
    /// Ouvre un dossier : un type précis si l'objet le désigne, sinon tiré au sort.
    pub fn open_case(&mut self, c: ClubIdx, subject: &str, by_you: bool) -> Result<u32, String> {
        if self.clubs[c].country != "MIR" {
            return Err("la MFA n'enquête que sur les clubs de Miréva".into());
        }
        if self.cases.iter().any(|x| x.club_uid == self.clubs[c].uid && x.outcome.is_none()) {
            return Err("un dossier est déjà ouvert sur ce club".into());
        }
        let id = self.cases.iter().map(|x| x.id).chain(self.investigations.iter().map(|i| i.id)).max().unwrap_or(0) + 1;
        let mut rng = WorldSeed(self.seed).stream(&format!("case/{id}/{}", self.day));
        let norm = fws_rules::pyramid::normalize;
        let ti = TYPES.iter().position(|t| !subject.is_empty() && (norm(subject).contains(&norm(t.kind)) || norm(subject).contains(&norm(t.subject)))).unwrap_or(rng.below(TYPES.len() as u64) as usize);
        let t = &TYPES[ti];
        let guilty = rng.below(100) < 50;
        let amount = round_eur(params::tv_monthly(self.level(c)) * (2 + rng.below(9) as i64) / 10).max(1_000_00);
        let club = self.clubs[c].name.clone();
        let day = self.day;
        let fill = |s: &str| s.replace("{club}", &club).replace("{m}", &Money(amount).to_string());
        let mut x = Case {
            id, club_uid: self.clubs[c].uid.clone(), club: club.clone(), kind: t.kind.into(),
            subject: if subject.trim().is_empty() { t.subject.into() } else { subject.trim().into() },
            question: fill(t.question), opened_day: day, pieces: vec![], waiting: None, done: vec![], log: vec![(day, "Ouverture du dossier.".into())],
            amount, severity: t.severity, guilty, decision: None, decided_day: 0, outcome: None, followup: None, sanction: None,
        };
        piece(&mut x, day, "document", "Signalement initial", "Service de contrôle de la MFA", format!("{} Selon le signalement : {}.", fill(t.report), fill(t.v[0])), &fill(t.v[0]), 55, 1);
        let w = if guilty || rng.below(3) == 0 { t.v[0] } else { t.v[1] };
        piece(&mut x, day, "témoignage", "Audition d'un témoin", "Témoin sous couvert d'anonymat", format!("{} Sa version : {}.", fill(t.witness), fill(w)), &fill(w), 45, 1);
        piece(&mut x, day, "témoignage", "Réponse écrite du club", &format!("Direction de {club}"), format!("Le club conteste toute irrégularité. Sa version : {}.", fill(t.v[2])), &fill(t.v[2]), 40, -1);
        piece(&mut x, day, "preuve", "Pièce matérielle versée au dossier", "Archives de la MFA", format!("{} Cette pièce ne suffit pas à elle seule à trancher.", fill(t.record)), "", 70, 0);
        self.cases.push(x);
        self.news("Institutions", &format!("La MFA ouvre une enquête sur {club}"), t.subject);
        if !by_you {
            self.send_mail(&["mfa"], None, "Enquêtes", &format!("Nouveau dossier : {club}"), &format!("{} ({}). Quatre pièces sont à étudier avant toute décision.", t.subject, t.kind), vec![crate::deals::MailAct { label: "Ouvrir les dossiers".into(), kind: "page".into(), arg: "enquetes".into() }]);
        }
        Ok(id)
    }

    fn case_at(&self, id: u32) -> Result<usize, String> {
        let i = self.cases.iter().position(|c| c.id == id).ok_or("dossier inconnu")?;
        if self.cases[i].outcome.is_some() { Err("ce dossier est clos".into()) } else { Ok(i) }
    }

    pub fn case_read(&mut self, id: u32, piece: u32) -> Result<(), String> {
        let i = self.cases.iter().position(|c| c.id == id).ok_or("dossier inconnu")?;
        self.cases[i].pieces.iter_mut().find(|p| p.id == piece).ok_or("pièce inconnue")?.read = true;
        Ok(())
    }

    /// Acte d'enquête : le résultat arrive après un délai, sous forme de nouvelles pièces.
    pub fn case_action(&mut self, id: u32, action: &str) -> Result<String, String> {
        let i = self.case_at(id)?;
        let (_, label, days) = ACTIONS.iter().find(|a| a.0 == action).ok_or("acte inconnu")?;
        if self.cases[i].decision.is_some() {
            return Err("une décision a déjà été rendue".into());
        }
        if let Some((_, d)) = &self.cases[i].waiting {
            return Err(format!("un acte est déjà en cours, résultat attendu le {}", WorldDay(*d).to_civil()));
        }
        if self.cases[i].done.iter().any(|a| a == action) {
            return Err("cet acte a déjà été réalisé".into());
        }
        let due = self.day + days;
        self.cases[i].waiting = Some((action.into(), due));
        self.cases[i].log.push((self.day, format!("{label} lancée.")));
        Ok(format!("{label} lancée. Résultat attendu le {}.", WorldDay(due).to_civil()))
    }

    pub fn case_analysis(&self, id: u32) -> Option<Analysis> {
        let c = self.cases.iter().find(|c| c.id == id)?;
        let (mut charge, mut total) = (0.0, 0.0);
        for p in c.pieces.iter().filter(|p| p.lean != 0) {
            total += p.reliability as f64;
            if p.lean > 0 { charge += p.reliability as f64; }
        }
        let ratio = if total > 0.0 { charge / total } else { 0.5 };
        let risk = ((ratio * 75.0) as i32 + c.severity as i32 * 8).clamp(5, 98) as u8;
        // Versions différentes de la même question.
        let mut versions: Vec<(&str, Vec<&Piece>)> = vec![];
        for p in c.pieces.iter().filter(|p| !p.claim.is_empty()) {
            match versions.iter_mut().find(|v| v.0 == p.claim) {
                Some(v) => v.1.push(p),
                None => versions.push((&p.claim, vec![p])),
            }
        }
        let mut inc: Vec<String> = vec![];
        for a in 0..versions.len() {
            for b in a + 1..versions.len() {
                inc.push(format!("« {} » ({}) contredit « {} » ({}).", versions[a].0, versions[a].1.iter().map(|p| p.title.as_str()).collect::<Vec<_>>().join(", "), versions[b].0, versions[b].1.iter().map(|p| p.title.as_str()).collect::<Vec<_>>().join(", ")));
            }
        }
        let own: Vec<&Piece> = c.pieces.iter().filter(|p| p.source.starts_with("Direction de")).collect();
        let changed = own.len() > 1 && own.iter().any(|p| p.claim != own[0].claim);
        if changed {
            inc.push("La direction du club a changé de version au cours du dossier.".into());
        }
        let mut suspicious: Vec<String> = c.pieces.iter().filter(|p| p.lean > 0).map(|p| format!("{} : la pièce indique « {} » (fiabilité estimée {} %).", p.title, p.claim, p.reliability)).collect();
        suspicious.extend(c.pieces.iter().filter(|p| p.lean == 0).map(|p| format!("{} : élément incomplet, à recouper.", p.title)));
        let mut gaps = vec![];
        for (k, l, d) in ACTIONS {
            if !c.done.iter().any(|x| x == k) && c.waiting.as_ref().is_none_or(|w| w.0 != k) && c.decision.is_none() {
                gaps.push(format!("{l} non réalisée ({d} jours)."));
            }
        }
        let unread = c.pieces.iter().filter(|p| !p.read).count();
        if unread > 0 {
            gaps.push(format!("{unread} pièce(s) que vous n'avez pas encore lue(s)."));
        }
        let strong = c.pieces.iter().any(|p| p.reliability >= 85);
        let ci = self.clubs.iter().position(|x| x.uid == c.club_uid);
        let (rank, n) = ci.map(|x| { let t = self.standings(&self.clubs[x].division, &self.clubs[x].group); (t.iter().position(|r| r.club == x).unwrap_or(0) + 1, t.len()) }).unwrap_or((0, 0));
        let conflict = ci.is_some_and(|x| self.clubs[x].controlled);
        let mut risks = vec![
            Risk { domain: "Juridique", level: if !strong { 2 } else if inc.len() > 1 { 1 } else { 0 }, text: if strong { "Une pièce solide appuie le dossier ; un recours reste possible si la sanction paraît disproportionnée.".into() } else { "Aucune pièce de fiabilité élevée : une sanction prononcée maintenant serait fragile en appel.".into() } },
            Risk { domain: "Financier", level: if ci.is_some_and(|x| self.clubs[x].balance < c.amount * 2) { 2 } else { 1 }, text: format!("Montant en jeu : {}. Solde actuel du club : {}. Une amende annulée devrait être remboursée.", Money(c.amount), ci.map(|x| Money(self.clubs[x].balance).to_string()).unwrap_or_default()) },
            Risk { domain: "Sportif", level: if rank <= 3 || rank + 3 > n { 2 } else { 1 }, text: format!("{} est {rank}e sur {n} : un retrait de points peut changer une montée ou une descente.", c.club) },
            Risk { domain: "Institutionnel", level: if conflict || self.mfa_trust < 50 { 2 } else { 1 }, text: if conflict { "Vous exercez aussi une fonction dans ce club : votre décision sera perçue comme un conflit d'intérêts.".into() } else { format!("Confiance envers la MFA : {}/100. Une erreur la fera baisser, ainsi que les droits télévisés de tous les clubs.", self.mfa_trust) } },
        ];
        risks.sort_by_key(|r| std::cmp::Reverse(r.level));
        let label = if risk >= 70 { "Risque élevé" } else if risk >= 45 { "Risque modéré" } else { "Risque faible" };
        let summary = format!("{label}. {} pièce(s) à charge, {} à décharge, {} contradiction(s). {} L'analyse repose sur les pièces disponibles et peut se tromper : la décision vous appartient.",
            c.pieces.iter().filter(|p| p.lean > 0).count(), c.pieces.iter().filter(|p| p.lean < 0).count(), inc.len(),
            if strong { "Le dossier contient au moins une preuve solide." } else { "Les preuves restent insuffisantes pour conclure." });
        Some(Analysis {
            risk, risk_label: label, summary, suspicious, inconsistencies: inc, gaps, risks,
            consequences: vec![
                ("Classer sans suite".into(), "Si la faute est réelle, l'affaire peut ressortir dans la presse : perte de confiance et réouverture du dossier.".into()),
                ("Décision administrative".into(), "Mise en demeure et retrait possible de la licence : le club ne peut plus monter. Annulée en appel si le club est innocent.".into()),
                ("Sanction disciplinaire".into(), "Points, amende et interdiction de recrutement immédiats. En cas d'erreur : annulation, remboursement et forte perte de confiance.".into()),
                ("Transmettre".into(), "L'instance saisie rend son jugement sous 45 jours. La MFA ne maîtrise plus la sanction, mais le risque d'erreur est réduit.".into()),
            ],
        })
    }

    /// Décision du Directeur. Toutes les pièces doivent avoir été lues.
    pub fn case_decide(&mut self, id: u32, decision: &str, motive: &str, points: i32, fine_euros: i64, ban_days: i64, licence: bool) -> Result<String, String> {
        let i = self.case_at(id)?;
        if self.cases[i].decision.is_some() {
            return Err("une décision a déjà été rendue".into());
        }
        if self.cases[i].waiting.is_some() {
            return Err("attendez le résultat de l'acte d'enquête en cours".into());
        }
        let unread = self.cases[i].pieces.iter().filter(|p| !p.read).count();
        if unread > 0 {
            return Err(format!("étudiez d'abord toutes les pièces : {unread} n'ont pas été lues"));
        }
        if motive.trim().is_empty() {
            return Err("motif obligatoire".into());
        }
        if !(0..=30).contains(&points) || fine_euros < 0 || !(0..=730).contains(&ban_days) {
            return Err("sanction invalide (0 à 30 points, amende positive, 730 jours au plus)".into());
        }
        let c = self.idx(&self.cases[i].club_uid.clone());
        let club = self.clubs[c].name.clone();
        let mut rng = WorldSeed(self.seed).stream(&format!("case-follow/{id}"));
        let delay = 15 + rng.below(20) as i64;
        let label = match decision {
            "classer" => {
                self.news("Institutions", &format!("Enquête classée sans suite : {club}"), motive.trim());
                "Classement sans suite"
            }
            "administratif" => {
                if licence {
                    self.set_licence(c, false, &format!("Dossier n° {id} : {}", motive.trim()));
                } else {
                    self.news("Institutions", &format!("Mise en demeure de {club}"), motive.trim());
                }
                self.cases[i].sanction = Some((self.season, 0, 0, 0, licence));
                "Décision administrative"
            }
            "disciplinaire" => {
                if points == 0 && fine_euros == 0 && ban_days == 0 {
                    return Err("indiquez au moins une sanction".into());
                }
                self.sanction(c, points, fine_euros * 100, ban_days, &format!("Dossier n° {id} : {}", motive.trim()));
                self.cases[i].sanction = Some((self.season, points, fine_euros * 100, ban_days, false));
                "Sanction disciplinaire"
            }
            "transmettre" => {
                self.news("Institutions", &format!("Le dossier {club} est transmis à une autre instance"), motive.trim());
                "Transmission à une autre instance"
            }
            _ => return Err("décision inconnue".into()),
        };
        let due = self.day + if decision == "transmettre" { 45 } else { delay };
        let day = self.day;
        let x = &mut self.cases[i];
        x.decision = Some(label.into());
        x.decided_day = day;
        x.followup = Some((due, decision.into()));
        x.log.push((day, format!("Décision : {label}. Motif : {}", motive.trim())));
        Ok(format!("{label} enregistrée pour {club}. Les suites seront connues prochainement."))
    }

    fn trust(&mut self, d: i32) {
        self.mfa_trust = (self.mfa_trust as i32 + d).clamp(0, 100) as u8;
    }

    /// Chaque jour : résultats des actes, suites des décisions, nouveaux signalements.
    pub(crate) fn cases_tick(&mut self) {
        let day = self.day;
        for i in 0..self.cases.len() {
            if let Some((action, due)) = self.cases[i].waiting.clone() {
                if due <= day {
                    self.case_result(i, &action);
                }
            }
            if let Some((due, kind)) = self.cases[i].followup.clone() {
                if due <= day {
                    self.cases[i].followup = None;
                    self.case_followup(i, &kind);
                }
            }
        }
        if self.holds("mfa") && WorldDay(day).to_civil().day == 1 && self.cases.iter().filter(|c| c.decision.is_none()).count() < 4 {
            let mut rng = WorldSeed(self.seed).stream(&format!("case-new/{day}"));
            if rng.below(100) < 60 {
                let mir: Vec<ClubIdx> = (0..self.clubs.len()).filter(|&c| self.clubs[c].country == "MIR" && self.level(c) <= 5).collect();
                if !mir.is_empty() {
                    let c = mir[rng.below(mir.len() as u64) as usize];
                    let _ = self.open_case(c, "", false);
                }
            }
        }
    }

    fn case_result(&mut self, i: usize, action: &str) {
        let day = self.day;
        let x = &mut self.cases[i];
        x.waiting = None;
        x.done.push(action.into());
        let Some(t) = TYPES.iter().find(|t| t.kind == x.kind) else { return };
        let (club, amount, guilty) = (x.club.clone(), x.amount, x.guilty);
        let fill = |s: &str| s.replace("{club}", &club).replace("{m}", &Money(amount).to_string());
        let (truth, lean) = if guilty { (fill(t.v[0]), 1) } else { (fill(t.v[2]), -1) };
        let dir = format!("Direction de {club}");
        match action {
            "approfondir" => {
                piece(x, day, "preuve", t.deep[0], "Enquêteurs mandatés", format!("Conclusion de la vérification : {truth}."), &truth, 92, lean);
                piece(x, day, "document", t.deep[1], "Expert indépendant", format!("L'expert retient la même version que les vérifications : {truth}. Il réserve son avis sur les responsabilités individuelles."), &truth, 80, lean);
            }
            "informations" => {
                if guilty {
                    piece(x, day, "document", "Documents complémentaires du club", &dir, format!("Le club envoie un dossier incomplet : deux annexes manquent. Il parle désormais de : {}.", fill(t.v[3])), &fill(t.v[3]), 50, 1);
                } else {
                    piece(x, day, "document", "Documents complémentaires du club", &dir, format!("Le club envoie les originaux demandés, datés et signés, qui confirment : {truth}."), &truth, 72, -1);
                }
            }
            _ => {
                if guilty {
                    piece(x, day, "témoignage", "Procès-verbal de convocation", &dir, format!("Interrogé, le représentant hésite et avance une autre explication : {}.", fill(t.v[3])), &fill(t.v[3]), 55, 1);
                } else {
                    piece(x, day, "témoignage", "Procès-verbal de convocation", &dir, format!("Le représentant maintient sa version sans se contredire : {truth}. Le témoin à charge ne s'est pas présenté."), &truth, 60, -1);
                }
            }
        }
        x.log.push((day, "Nouvelles pièces versées au dossier.".into()));
        self.send_mail(&["mfa"], None, "Enquêtes", &format!("Nouvelles pièces : {club}"), "Le résultat de l'acte d'enquête est disponible. L'analyse du dossier a été mise à jour.", vec![crate::deals::MailAct { label: "Ouvrir les dossiers".into(), kind: "page".into(), arg: "enquetes".into() }]);
    }

    fn case_followup(&mut self, i: usize, kind: &str) {
        let x = self.cases[i].clone();
        let c = self.idx(&x.club_uid);
        let conflict = if self.clubs[c].controlled { 4 } else { 0 };
        let text = match (kind, x.guilty) {
            ("classer", true) => {
                // La presse révèle l'affaire : confiance en baisse, dossier rouvert.
                self.trust(-12 - conflict);
                self.news("Institutions", &format!("Révélations sur {} : la MFA critiquée", x.club), "Un dossier classé sans suite refait surface.");
                let day = self.day;
                let y = &mut self.cases[i];
                y.decision = None;
                y.log.push((day, "La presse publie de nouveaux éléments : dossier rouvert.".into()));
                let t = TYPES.iter().find(|t| t.kind == y.kind).map(|t| t.v[0]).unwrap_or("");
                let claim = t.replace("{club}", &x.club).replace("{m}", &Money(x.amount).to_string());
                piece(y, day, "document", "Enquête de presse", "Presse nationale", format!("Le journal publie des échanges internes confirmant : {claim}."), &claim, 86, 1);
                self.send_mail(&["mfa"], None, "Enquêtes", &format!("Dossier rouvert : {}", x.club), "La presse publie des éléments nouveaux. La confiance envers la MFA baisse et une nouvelle décision est attendue.", vec![crate::deals::MailAct { label: "Ouvrir les dossiers".into(), kind: "page".into(), arg: "enquetes".into() }]);
                return;
            }
            ("classer", false) => { self.trust(3); "Aucun élément nouveau : le classement est jugé justifié.".to_string() }
            ("transmettre", true) => {
                let (pts, fine) = (x.severity as i32 * 2, x.amount * x.severity as i64 / 2);
                self.sanction(c, pts, round_eur(fine), if x.severity >= 3 { 120 } else { 0 }, &format!("Jugement de l'instance saisie, dossier n° {}", x.id));
                self.trust(4);
                format!("L'instance saisie reconnaît la faute : {pts} point(s) retiré(s) et amende de {}.", Money(fine))
            }
            ("transmettre", false) => { self.trust(1); "L'instance saisie blanchit le club. La MFA est saluée pour sa prudence.".to_string() }
            (_, false) => {
                // Innocent sanctionné : annulation, remboursement, perte de confiance.
                if let Some((season, pts, fine, ban, lic)) = x.sanction {
                    if season == self.season { self.clubs[c].points_penalty -= pts; }
                    if fine > 0 { self.pay(c, fine, "amende", &format!("Amende annulée, dossier n° {}", x.id)); }
                    if ban > 0 { self.clubs[c].transfer_ban_until = self.day; }
                    if lic { self.set_licence(c, true, "Décision annulée en appel"); }
                }
                self.trust(-15 - conflict);
                self.news("Institutions", &format!("Sanction annulée en appel : {}", x.club), "La MFA est désavouée ; les sanctions sont effacées et les amendes remboursées.");
                "Le club gagne en appel : la sanction est annulée et l'amende remboursée. Forte perte de confiance envers la MFA.".to_string()
            }
            (_, true) => {
                let (pts, fine) = x.sanction.map(|s| (s.1, s.2)).unwrap_or((0, 0));
                if pts > x.severity as i32 * 5 || fine > x.amount * 5 {
                    let back = pts / 2;
                    if x.sanction.is_some_and(|s| s.0 == self.season) { self.clubs[c].points_penalty -= back; }
                    let refund = round_eur(fine / 2);
                    if refund > 0 { self.pay(c, refund, "amende", &format!("Amende réduite, dossier n° {}", x.id)); }
                    self.trust(-4);
                    format!("La faute est confirmée, mais la sanction est jugée disproportionnée : réduite de moitié ({back} point(s) rendus).")
                } else {
                    self.trust(6 - conflict);
                    "La décision est confirmée : la faute est établie et la sanction jugée proportionnée.".to_string()
                }
            }
        };
        let day = self.day;
        let y = &mut self.cases[i];
        y.outcome = Some(text.clone());
        y.log.push((day, text.clone()));
        self.send_mail(&["mfa"], None, "Enquêtes", &format!("Suites du dossier {}", x.club), &format!("{text} Confiance envers la MFA : {}/100.", self.mfa_trust), vec![]);
        if self.clubs[c].controlled {
            self.send_mail(&["president"], Some(c), "Administratif", "Suites de l'enquête de la MFA", &text, vec![]);
        }
    }
}
