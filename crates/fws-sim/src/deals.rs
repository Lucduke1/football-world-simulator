//! Transferts négociés et boîte mail (V0.9).
//! Deux négociations distinctes : (1) club contre club pour l'indemnité, (2) joueur contre futur club pour le contrat.
//! Les clubs de l'IA répondent immédiatement selon des règles déterministes (prix demandé, seuils, nombre de tours).

use crate::model::*;
use crate::params;
use crate::world::World;
use fws_core::{Money, WorldDay};
use fws_rng::WorldSeed;
use serde::{Deserialize, Serialize};

pub const STAGE_CLUBS: u8 = 0;
pub const STAGE_PLAYER: u8 = 1;
pub const STAGE_DONE: u8 = 2;
pub const STAGE_REJECTED: u8 = 3;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Exchange {
    pub day: i64,
    pub who: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Deal {
    pub id: u32,
    pub player: PlayerIdx,
    /// Club contrôlé impliqué.
    pub me: ClubIdx,
    /// Autre club (vendeur si j'achète, acheteur si je vends) ; `None` = joueur libre.
    pub other: Option<ClubIdx>,
    pub selling: bool,
    pub stage: u8,
    pub fee: i64,
    pub bonus: i64,
    pub sell_on: u8,
    pub swap: Option<PlayerIdx>,
    /// Achat : prix demandé par le vendeur. Vente : plafond caché de l'acheteur.
    pub ask: i64,
    pub wage: i64,
    pub years: i32,
    pub signing: i64,
    pub perf_bonus: i64,
    pub want_wage: i64,
    pub rounds: u8,
    pub opened: i64,
    pub history: Vec<Exchange>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MailAct {
    pub label: String,
    pub kind: String,
    pub arg: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mail {
    pub id: u32,
    pub day: i64,
    /// Rôles destinataires.
    pub roles: Vec<String>,
    pub club: Option<ClubIdx>,
    pub category: String,
    pub subject: String,
    pub body: String,
    pub read: bool,
    pub starred: bool,
    pub acts: Vec<MailAct>,
    pub done: bool,
}

const CLUB_ROLES: [&str; 2] = ["president", "sporting_director"];

fn act(label: &str, kind: &str, arg: &str) -> MailAct {
    MailAct { label: label.into(), kind: kind.into(), arg: arg.into() }
}

impl World {
    // ---------- Boîte mail ----------
    pub fn send_mail(&mut self, roles: &[&str], club: Option<ClubIdx>, category: &str, subject: &str, body: &str, acts: Vec<MailAct>) -> u32 {
        let id = self.next_mail;
        self.next_mail += 1;
        self.mails.push(Mail {
            id,
            day: self.day,
            roles: roles.iter().map(|r| r.to_string()).collect(),
            club,
            category: category.into(),
            subject: subject.into(),
            body: body.into(),
            read: false,
            starred: false,
            acts,
            done: false,
        });
        if self.mails.len() > 800 {
            if let Some(i) = self.mails.iter().position(|m| m.read && !m.starred && (m.acts.is_empty() || m.done)) {
                self.mails.remove(i);
            }
        }
        id
    }

    pub fn mail_read(&mut self, id: u32) {
        if let Some(m) = self.mails.iter_mut().find(|m| m.id == id) {
            m.read = true;
        }
    }
    pub fn mail_star(&mut self, id: u32) {
        if let Some(m) = self.mails.iter_mut().find(|m| m.id == id) {
            m.starred = !m.starred;
        }
    }

    /// Exécute l'action d'un message ; renvoie un texte de confirmation ou une page à ouvrir (« page:xxx »).
    pub fn mail_action(&mut self, id: u32, kind: &str, arg: &str) -> Result<String, String> {
        let m = self.mails.iter().find(|m| m.id == id).cloned().ok_or("message introuvable")?;
        if m.done && !matches!(kind, "page" | "deal_open") {
            return Err("ce message a déjà reçu une réponse".into());
        }
        let out = match kind {
            "page" => return Ok(format!("page:{arg}")),
            "deal_open" => return Ok(format!("deal:{arg}")),
            "deal_accept" => self.deal_sell_respond(arg.parse().map_err(|_| "offre invalide")?, "accept", 0)?,
            "deal_refuse" => self.deal_sell_respond(arg.parse().map_err(|_| "offre invalide")?, "refuse", 0)?,
            "scout_open" => {
                let c = m.club.ok_or("club inconnu")?;
                let p = self.players.iter().position(|p| p.uid == arg).ok_or("joueur inconnu")?;
                let did = self.open_buy(c, p)?;
                if let Some(mm) = self.mails.iter_mut().find(|x| x.id == id) {
                    mm.read = true;
                }
                return Ok(format!("deal:{did}"));
            }
            "sponsor_accept" => {
                let c = m.club.ok_or("club inconnu")?;
                let amount: i64 = arg.parse().map_err(|_| "montant invalide")?;
                self.pay(c, amount, "sponsors", "Contrat de sponsoring signé");
                format!("Sponsor accepté : {} versés.", Money(amount))
            }
            "loan_accept" => self.loan_accept(arg)?,
            "loan_refuse" => "Prêt refusé.".into(),
            "sponsor_refuse" => "Proposition déclinée.".into(),
            "ack" => "Pris en compte.".into(),
            _ => return Err("action inconnue".into()),
        };
        if let Some(mm) = self.mails.iter_mut().find(|x| x.id == id) {
            mm.done = true;
            mm.read = true;
        }
        Ok(out)
    }

    // ---------- Marché ----------
    /// Clubs de l'IA susceptibles d'être intéressés par le joueur (besoin sportif et moyens financiers).
    pub fn interested_clubs(&self, p: PlayerIdx) -> Vec<ClubIdx> {
        self.interested_among(p, &self.squads())
    }

    /// Même règle, avec les effectifs (`squads`) déjà établis : pour les listes de joueurs.
    pub fn interested_among(&self, p: PlayerIdx, squads: &[Vec<PlayerIdx>]) -> Vec<ClubIdx> {
        let pl = &self.players[p];
        let value = self.market_value(p);
        // Un joueur mis sur la liste des transferts attire davantage de clubs (V0.12).
        let listed = self.listed.iter().any(|(q, _)| *q == p);
        let mut v: Vec<ClubIdx> = (0..self.clubs.len())
            .filter(|&c| self.clubs[c].kind == 0 && !self.clubs[c].controlled && Some(c) != pl.club && self.clubs[c].transfer_ban_until <= self.day)
            .filter(|&c| self.clubs[c].balance / if self.clubs[c].country != "MIR" { if listed { 1 } else { 2 } } else if listed { 3 } else { 4 } >= value)
            .filter(|&c| {
                let weakest = squads[c].iter().filter(|&&q| self.players[q].pos.line() == pl.pos.line()).map(|&q| self.players[q].gen()).min().unwrap_or(0);
                weakest + if listed { 0 } else { 3 } < pl.gen()
            })
            .collect();
        v.sort_by_key(|&c| (std::cmp::Reverse(self.clubs[c].reputation), c));
        // Des clubs de Miréva et des clubs européens (V0.13).
        let (mut local, mut abroad): (Vec<ClubIdx>, Vec<ClubIdx>) = v.into_iter().partition(|&c| self.clubs[c].country == "MIR");
        local.truncate(if listed { 4 } else { 2 });
        abroad.truncate(if listed { 3 } else { 1 });
        let mut v = local;
        v.extend(abroad);
        v
    }

    /// Statut de marché d'un joueur d'un club de l'IA : libre, transférable, prêtable ou sous contrat.
    pub fn market_status(&self, p: PlayerIdx) -> &'static str {
        self.market_status_ranked(p, |c| self.rank_in(c, p))
    }

    /// Même règle ; `rank` donne le rang du joueur dans son club.
    pub fn market_status_ranked(&self, p: PlayerIdx, rank: impl Fn(ClubIdx) -> usize) -> &'static str {
        let pl = &self.players[p];
        let Some(c) = pl.club else { return "libre" };
        if self.clubs[c].controlled {
            return if self.listed.iter().any(|(q, _)| *q == p) { "transférable" } else if self.loan_listed.contains(&p) { "prêtable" } else { "sous contrat" };
        }
        let rank = rank(c);
        let age = pl.age(WorldDay(self.day));
        if pl.contract_end_year <= self.season + 1 || rank >= 18 || age >= 33 {
            "transférable"
        } else if (rank >= 12 || age < 21) && rank >= 8 {
            "prêtable"
        } else {
            "sous contrat"
        }
    }

    // ---------- Achat : négociation club puis joueur ----------
    pub fn open_buy(&mut self, me: ClubIdx, p: PlayerIdx) -> Result<u32, String> {
        if !self.clubs[me].controlled {
            return Err("réservé à vos clubs".into());
        }
        if self.players[p].team != 0 || self.players[p].retired {
            return Err("joueur indisponible".into());
        }
        if self.players[p].club == Some(me) {
            return Err("le joueur est déjà dans votre club".into());
        }
        if let Some(d) = self.deals.iter().find(|d| d.player == p && d.me == me && !d.selling && d.stage < STAGE_DONE) {
            return Ok(d.id);
        }
        if self.players[p].club.is_some_and(|c| self.clubs[c].controlled) {
            return Err("joueur d'un de vos clubs : utilisez un prêt".into());
        }
        if self.clubs[me].transfer_ban_until > self.day {
            return Err("votre club est sous interdiction de recrutement (MFA)".into());
        }
        let other = self.players[p].club;
        let ask = if other.is_some() { self.asking_for(p, me) } else { 0 };
        let years = 3;
        let want = self.negotiated_wage(p, me, years);
        let id = self.next_deal;
        self.next_deal += 1;
        let who = other.map(|c| self.clubs[c].name.clone()).unwrap_or_else(|| "Joueur libre".into());
        let text = if other.is_some() { format!("{who} demande {} pour {}.", Money(ask), self.players[p].name) } else { format!("{} est libre : discussion directe sur le contrat.", self.players[p].name) };
        self.deals.push(Deal {
            id, player: p, me, other, selling: false,
            stage: if other.is_some() { STAGE_CLUBS } else { STAGE_PLAYER },
            fee: 0, bonus: 0, sell_on: 0, swap: None, ask, wage: want, years, signing: 0, perf_bonus: 0, want_wage: want, rounds: 0, opened: self.day,
            history: vec![Exchange { day: self.day, who, text }],
        });
        Ok(id)
    }

    /// Salaire hebdomadaire attendu par le joueur pour rejoindre `c` (prestige du club comparé à l'actuel).
    pub fn negotiated_wage(&self, p: PlayerIdx, c: ClubIdx, years: i32) -> i64 {
        let base = self.signing_wage(p, c, years) as f64;
        let prestige = match self.players[p].club {
            Some(o) if self.clubs[c].reputation + 10 < self.clubs[o].reputation => 1.2,
            Some(o) if self.clubs[c].reputation > self.clubs[o].reputation + 10 => 0.95,
            _ => 1.0,
        };
        round_eur((base * prestige) as i64)
    }

    fn deal_mut(&mut self, id: u32) -> Result<usize, String> {
        self.deals.iter().position(|d| d.id == id).ok_or_else(|| "négociation introuvable".to_string())
    }

    fn log(&mut self, i: usize, who: &str, text: String) {
        let day = self.day;
        self.deals[i].history.push(Exchange { day, who: who.into(), text });
    }

    /// Étape 1 — offre au club vendeur : indemnité, bonus, pourcentage à la revente, échange éventuel.
    pub fn deal_offer(&mut self, id: u32, fee: i64, bonus: i64, sell_on: u8, swap: Option<PlayerIdx>) -> Result<String, String> {
        let i = self.deal_mut(id)?;
        let d = self.deals[i].clone();
        if d.stage != STAGE_CLUBS || d.selling {
            return Err("cette étape est terminée".into());
        }
        if fee < 0 || bonus < 0 || sell_on > 30 {
            return Err("montants invalides (revente : 30 % au plus)".into());
        }
        if fee + bonus > self.clubs[d.me].balance.max(0) {
            return Err("votre solde ne couvre pas cette offre".into());
        }
        let seller = d.other.ok_or("pas de club vendeur")?;
        if let Some(s) = swap {
            if self.players[s].club != Some(d.me) {
                return Err("le joueur proposé en échange n'est pas dans votre club".into());
            }
        }
        let swap_value = swap.map(|s| round_eur(self.market_value(s) * 9 / 10)).unwrap_or(0);
        let resale = self.market_value(d.player) * sell_on as i64 / 100 / 4;
        let worth = fee + bonus + swap_value + resale;
        let sname = self.clubs[seller].name.clone();
        let mut line = format!("Offre : {} + bonus {}", Money(fee), Money(bonus));
        if sell_on > 0 { line += &format!(" + {sell_on} % à la revente"); }
        if let Some(s) = swap { line += &format!(" + échange avec {}", self.players[s].name); }
        self.log(i, "Vous", line);
        self.deals[i].rounds += 1;
        let ratio = worth as f64 / d.ask.max(1) as f64;
        let (fee_set, msg);
        if ratio >= 1.0 {
            self.deals[i].stage = STAGE_PLAYER;
            fee_set = true;
            msg = format!("{sname} accepte l'offre. Passez à la négociation avec le joueur.");
            self.log(i, &sname, "Offre acceptée. Vous pouvez discuter du contrat avec le joueur.".into());
        } else if ratio >= 0.88 {
            let new_ask = round_eur(worth + (d.ask - worth) / 2);
            self.deals[i].ask = new_ask.max(round_eur(worth) + 100);
            fee_set = false;
            msg = format!("{sname} fait une contre-proposition : {}.", Money(self.deals[i].ask));
            self.log(i, &sname, format!("Contre-proposition : il nous faut {} au total.", Money(self.deals[i].ask)));
        } else if ratio >= 0.65 {
            self.deals[i].ask = round_eur(d.ask * 98 / 100);
            fee_set = false;
            msg = format!("{sname} juge l'offre insuffisante (demande actuelle : {}).", Money(self.deals[i].ask));
            self.log(i, &sname, "Offre insuffisante. Revenez avec mieux.".into());
        } else {
            fee_set = false;
            msg = format!("{sname} rejette l'offre : très en dessous de ses attentes.");
            self.log(i, &sname, "Offre rejetée : très loin de notre estimation.".into());
        }
        if fee_set {
            let dd = &mut self.deals[i];
            dd.fee = fee;
            dd.bonus = bonus;
            dd.sell_on = sell_on;
            dd.swap = swap;
        } else if self.deals[i].rounds >= 6 {
            self.deals[i].stage = STAGE_REJECTED;
            self.log(i, &sname, "Nous mettons fin aux discussions.".into());
            return Ok(format!("{sname} met fin aux discussions."));
        }
        Ok(msg)
    }

    /// Étape 2 — contrat du joueur : salaire hebdomadaire, durée, prime à la signature et primes de performance (par an).
    pub fn deal_contract(&mut self, id: u32, wage: i64, years: i32, signing: i64, perf_bonus: i64) -> Result<String, String> {
        let i = self.deal_mut(id)?;
        let d = self.deals[i].clone();
        if d.stage != STAGE_PLAYER || d.selling {
            return Err("l'accord entre clubs doit d'abord être conclu".into());
        }
        if !(1..=params::MAX_CONTRACT_YEARS).contains(&years) {
            return Err(format!("durée de 1 à {} ans", params::MAX_CONTRACT_YEARS));
        }
        if wage < 0 || signing < 0 || perf_bonus < 0 {
            return Err("montants invalides".into());
        }
        if d.fee + d.bonus + signing > self.clubs[d.me].balance.max(0) {
            return Err("votre solde ne couvre pas indemnité, bonus et prime de signature".into());
        }
        let pname = self.players[d.player].name.clone();
        let want = self.negotiated_wage(d.player, d.me, years);
        let package = wage as f64 + signing as f64 / (years as f64 * 52.0) + perf_bonus as f64 / 52.0 * 0.5;
        self.log(i, "Vous", format!("Contrat : {}/semaine, {years} an(s), prime de signature {}, primes de performance {}/an.", Money(wage), Money(signing), Money(perf_bonus)));
        self.deals[i].rounds += 1;
        self.deals[i].want_wage = want;
        if package >= want as f64 {
            let dd = &mut self.deals[i];
            dd.wage = wage;
            dd.years = years;
            dd.signing = signing;
            dd.perf_bonus = perf_bonus;
            self.log(i, &pname, "J'accepte ces conditions.".into());
            return self.finish_buy(i);
        }
        if package >= want as f64 * 0.9 && self.deals[i].rounds < 6 {
            self.deals[i].want_wage = want;
            self.log(i, &pname, format!("Presque : il me faudrait environ {} par semaine au total.", Money(want)));
            return Ok(format!("{pname} demande un peu plus (environ {} par semaine).", Money(want)));
        }
        if self.deals[i].rounds >= 6 {
            self.deals[i].stage = STAGE_REJECTED;
            self.log(i, &pname, "Je ne signerai pas ici.".into());
            return Ok(format!("{pname} met fin aux discussions."));
        }
        self.log(i, &pname, "Ces conditions sont très en dessous de mes attentes.".into());
        Ok(format!("{pname} refuse : conditions trop faibles."))
    }

    fn finish_buy(&mut self, i: usize) -> Result<String, String> {
        let d = self.deals[i].clone();
        let name = self.players[d.player].name.clone();
        let cname = self.clubs[d.me].name.clone();
        if let Some(seller) = d.other {
            self.execute_transfer(d.player, d.me, d.fee, "transfert")?;
            if d.bonus > 0 {
                self.pay(d.me, -d.bonus, "transferts", &format!("Bonus de transfert : {name}"));
                self.pay(seller, d.bonus, "transferts", &format!("Bonus de transfert : {name}"));
            }
            if d.sell_on > 0 {
                self.sell_ons.push((d.player, seller, d.sell_on));
            }
            if let Some(s) = d.swap {
                self.execute_transfer(s, seller, 0, "échange")?;
            }
        } else {
            self.execute_transfer(d.player, d.me, 0, "libre")?;
        }
        self.players[d.player].wage = d.wage;
        self.players[d.player].contract_end_year = self.season + d.years;
        if d.signing > 0 {
            self.pay(d.me, -d.signing, "primes_joueurs", &format!("Prime de signature : {name}"));
        }
        self.deals[i].stage = STAGE_DONE;
        let total = d.fee + d.bonus + d.signing;
        self.send_mail(&CLUB_ROLES, Some(d.me), "Transferts", &format!("Transfert conclu : {name}"), &format!("{name} signe à {cname} jusqu'en {} : indemnité {}, bonus {}, salaire {} par semaine, prime de signature {}. Coût immédiat : {}.", self.season + d.years, Money(d.fee), Money(d.bonus), Money(d.wage), Money(d.signing), Money(total)), vec![act("Voir le joueur", "page", "joueurs")]);
        Ok(format!("{name} rejoint {cname}."))
    }

    pub fn deal_cancel(&mut self, id: u32) -> Result<(), String> {
        let i = self.deal_mut(id)?;
        if self.deals[i].stage >= STAGE_DONE {
            return Err("négociation déjà terminée".into());
        }
        self.deals[i].stage = STAGE_REJECTED;
        self.log(i, "Vous", "Vous abandonnez la négociation.".into());
        Ok(())
    }

    // ---------- Vente : liste des transferts et offres reçues ----------
    pub fn list_player(&mut self, p: PlayerIdx, asking: i64) -> Result<String, String> {
        let c = self.players[p].club.ok_or("joueur sans club")?;
        if !self.clubs[c].controlled {
            return Err("réservé aux joueurs de vos clubs".into());
        }
        if asking <= 0 {
            return Err("prix demandé invalide".into());
        }
        self.listed.retain(|(q, _)| *q != p);
        self.listed.push((p, asking));
        Ok(format!("{} est sur la liste des transferts à {}.", self.players[p].name, Money(asking)))
    }
    pub fn unlist_player(&mut self, p: PlayerIdx) {
        self.listed.retain(|(q, _)| *q != p);
    }

    /// Réponse du président à une offre reçue : accepter, refuser ou contre-proposer un prix.
    pub fn deal_sell_respond(&mut self, id: u32, action: &str, counter: i64) -> Result<String, String> {
        let i = self.deal_mut(id)?;
        let d = self.deals[i].clone();
        if !d.selling || d.stage != STAGE_CLUBS {
            return Err("offre déjà traitée".into());
        }
        let buyer = d.other.ok_or("acheteur inconnu")?;
        let bname = self.clubs[buyer].name.clone();
        let pname = self.players[d.player].name.clone();
        match action {
            "refuse" => {
                self.deals[i].stage = STAGE_REJECTED;
                self.log(i, "Vous", "Offre refusée.".into());
                Ok(format!("Offre de {bname} refusée."))
            }
            "accept" => {
                if self.players[d.player].club != Some(d.me) {
                    self.deals[i].stage = STAGE_REJECTED;
                    return Err("le joueur a déjà quitté le club".into());
                }
                if self.clubs[buyer].balance < d.fee {
                    self.deals[i].stage = STAGE_REJECTED;
                    return Err(format!("{bname} ne peut plus financer cette offre"));
                }
                self.log(i, "Vous", "Offre acceptée.".into());
                self.execute_transfer(d.player, buyer, d.fee, "transfert")?;
                self.listed.retain(|(q, _)| *q != d.player);
                self.deals[i].stage = STAGE_DONE;
                for o in self.deals.iter_mut().filter(|o| o.player == d.player && o.id != id && o.stage == STAGE_CLUBS) {
                    o.stage = STAGE_REJECTED;
                }
                self.send_mail(&CLUB_ROLES, Some(d.me), "Transferts", &format!("Départ de {pname}"), &format!("{pname} rejoint {bname} pour {}.", Money(d.fee)), vec![]);
                Ok(format!("{pname} est transféré à {bname} pour {}.", Money(d.fee)))
            }
            "counter" => {
                if counter <= 0 {
                    return Err("montant invalide".into());
                }
                self.log(i, "Vous", format!("Contre-proposition : {}.", Money(counter)));
                self.deals[i].rounds += 1;
                if counter <= d.ask {
                    self.deals[i].fee = counter;
                    self.log(i, &bname, "Accord : nous acceptons votre prix.".into());
                    return self.deal_sell_respond(id, "accept", 0);
                }
                if counter <= d.ask * 115 / 100 && self.deals[i].rounds < 5 {
                    let mid = round_eur(d.fee + (d.ask - d.fee) / 2);
                    self.deals[i].fee = mid.max(d.fee);
                    self.log(i, &bname, format!("Nous montons à {}.", Money(self.deals[i].fee)));
                    return Ok(format!("{bname} propose {}.", Money(self.deals[i].fee)));
                }
                self.deals[i].stage = STAGE_REJECTED;
                self.log(i, &bname, "Trop cher pour nous : nous nous retirons.".into());
                Ok(format!("{bname} se retire."))
            }
            _ => Err("action inconnue".into()),
        }
    }

    /// Prêt entrant : un club de l'IA prête un joueur « prêtable » contre 10 % de sa valeur.
    pub fn loan_in(&mut self, me: ClubIdx, p: PlayerIdx) -> Result<String, String> {
        if !self.clubs[me].controlled {
            return Err("réservé à vos clubs".into());
        }
        if self.market_status(p) != "prêtable" {
            return Err("ce joueur n'est pas disponible au prêt".into());
        }
        let owner = self.players[p].club.ok_or("joueur sans club")?;
        let fee = round_eur(self.market_value(p) / 10);
        if fee > self.clubs[me].balance.max(0) {
            return Err("solde insuffisant pour les frais de prêt".into());
        }
        self.pay(me, -fee, "transferts", &format!("Frais de prêt : {}", self.players[p].name));
        self.pay(owner, fee, "transferts", &format!("Prêt de {}", self.players[p].name));
        self.close_spell(p);
        self.loans.push((p, owner, me));
        self.players[p].club = Some(me);
        let name = self.players[p].name.clone();
        self.news("Transferts", &format!("{name} prêté à {}", self.clubs[me].name), "Retour prévu en fin de saison.");
        Ok(format!("{name} est prêté à {} (frais : {}).", self.clubs[me].name, Money(fee)))
    }

    /// Revente : verse le pourcentage convenu à l'ancien club (appelé par execute_transfer).
    pub(crate) fn pay_sell_on(&mut self, p: PlayerIdx, fee: i64, buyer: ClubIdx) {
        if fee <= 0 {
            return;
        }
        let dues: Vec<(ClubIdx, u8)> = self.sell_ons.iter().filter(|(q, _, _)| *q == p).map(|(_, c, pct)| (*c, *pct)).collect();
        for (c, pct) in dues {
            let share = round_eur(fee * pct as i64 / 100);
            if share > 0 && c != buyer {
                let pname = self.players[p].name.clone();
                if let Some(from) = self.players[p].club {
                    self.pay(from, -share, "transferts", &format!("Pourcentage à la revente : {pname}"));
                }
                self.pay(c, share, "transferts", &format!("Pourcentage à la revente : {pname}"));
            }
        }
        self.sell_ons.retain(|(q, _, _)| *q != p);
    }

    // ---------- Quotidien : offres de l'IA, courriers ----------
    pub fn deals_tick(&mut self) {
        let mut rng = WorldSeed(self.seed).stream(&format!("deals/{}", self.day));
        // Offres pour les joueurs sur la liste des transferts (et offres spontanées pour les joueurs clés).
        let controlled: Vec<ClubIdx> = (0..self.clubs.len()).filter(|&c| self.clubs[c].controlled && self.clubs[c].kind == 0).collect();
        for c in controlled {
            let sq = self.squad(c);
            for p in sq {
                let listed = self.listed.iter().find(|(q, _)| *q == p).map(|(_, a)| *a);
                let chance = if listed.is_some() { 30 } else if self.rank_in(c, p) < 3 && self.players[p].gen() >= 60 { 1 } else { 0 };
                if chance == 0 || rng.below(100) >= chance || self.deals.iter().any(|d| d.player == p && d.selling && d.stage == STAGE_CLUBS) {
                    continue;
                }
                let buyers = self.interested_clubs(p);
                if buyers.is_empty() {
                    continue;
                }
                let b = buyers[rng.below(buyers.len() as u64) as usize];
                let value = self.market_value(p);
                let base = listed.unwrap_or(value);
                let bid = round_eur((base as f64 * (0.78 + rng.next_unit() * 0.25)) as i64);
                let ceiling = (value as f64 * (1.05 + rng.next_unit() * 0.2)).max(bid as f64 * 1.05) as i64 / 100 * 100;
                let id = self.next_deal;
                self.next_deal += 1;
                let (bn, pn) = (self.clubs[b].name.clone(), self.players[p].name.clone());
                self.deals.push(Deal {
                    id, player: p, me: c, other: Some(b), selling: true, stage: STAGE_CLUBS, fee: bid, bonus: 0, sell_on: 0, swap: None,
                    ask: ceiling, wage: 0, years: 0, signing: 0, perf_bonus: 0, want_wage: 0, rounds: 0, opened: self.day,
                    history: vec![Exchange { day: self.day, who: bn.clone(), text: format!("Offre de {} pour {pn}.", Money(bid)) }],
                });
                self.send_mail(&CLUB_ROLES, Some(c), "Offres", &format!("Offre de {bn} pour {pn}"), &format!("{bn} propose {} pour {pn} (valeur estimée : {}).", Money(bid), Money(value)), vec![act("Accepter", "deal_accept", &id.to_string()), act("Refuser", "deal_refuse", &id.to_string()), act("Négocier", "deal_open", &id.to_string())]);
            }
        }
        // Les offres non traitées expirent au bout de 10 jours.
        let day = self.day;
        for d in self.deals.iter_mut().filter(|d| d.stage == STAGE_CLUBS && d.selling && day - d.opened > 10) {
            d.stage = STAGE_REJECTED;
            d.history.push(Exchange { day, who: "Système".into(), text: "Offre expirée.".into() });
        }
        let civ = WorldDay(self.day).to_civil();
        // Résumé mensuel du monde pour les rôles sans club : leaders et meilleur buteur (données réelles).
        if civ.day == 1 && !matches!(civ.month, 6 | 7) {
            if let Some(d) = self.pyramid.divisions.iter().find(|d| d.level == 1).map(|d| d.id.clone()) {
                let t = self.standings(&d, "A");
                if let Some(lead) = t.first() {
                    let scorer = (0..self.players.len()).filter(|&p| self.players[p].club.is_some_and(|c| self.clubs[c].country == "MIR")).max_by_key(|&p| (self.players[p].stats.goals, std::cmp::Reverse(p)));
                    let sc = scorer.map(|p| format!("Meilleur buteur : {} ({} buts).", self.players[p].name, self.players[p].stats.goals)).unwrap_or_default();
                    self.send_mail(&["player", "observer", "efl_manager"], None, "Actualités", "Le point sur la King's League", &format!("{} mène avec {} points en {} match(s). {sc}", self.clubs[lead.club].name, lead.points, lead.played), vec![act("Voir les ligues", "page", "championnats")]);
                }
            }
        }
        // Rapport d'effectif de l'entraîneur chaque lundi ; blessures signalées dès qu'elles surviennent.
        for c in 0..self.clubs.len() {
            if !self.clubs[c].controlled || self.clubs[c].kind != 0 {
                continue;
            }
            for p in self.squad(c) {
                let until = self.players[p].injured_until;
                if until > self.day && self.injury_seen.get(&p) != Some(&until) {
                    self.injury_seen.insert(p, until);
                    let (n, wk) = (self.players[p].name.clone(), (until - self.day + 6) / 7);
                    self.send_mail(&["coach", "president"], Some(c), "Médical", &format!("Blessure : {n}"), &format!("{n} est blessé pour environ {wk} semaine(s). Il est indisponible jusqu'au {}.", WorldDay(until).to_civil()), vec![act("Ouvrir la composition", "page", "formation")]);
                }
            }
            if crate::schedule::weekday(self.day) == 0 && civ.day <= 7 {
                let sq = self.squad(c);
                let inj = sq.iter().filter(|&&p| self.players[p].injured_until > self.day).count();
                let sus = sq.iter().filter(|&&p| self.players[p].suspended > 0).count();
                let mut best: Vec<PlayerIdx> = sq.clone();
                best.sort_by_key(|&p| std::cmp::Reverse(self.players[p].form));
                let top: Vec<String> = best.iter().take(3).map(|&p| format!("{} (forme {})", self.players[p].name, self.players[p].form)).collect();
                self.send_mail(&["coach", "president"], Some(c), "Effectif", "Rapport d'effectif du mois", &format!("{} joueur(s) blessé(s), {sus} suspendu(s). Joueurs en forme : {}.", inj, top.join(", ")), vec![act("Composition", "page", "formation")]);
            }
            // Recommandations de recrutement et propositions de sponsors : 1er du mois.
            if civ.day == 1 {
                if matches!(civ.month, 7 | 1) {
                    self.scouting_mail(c);
                }
                if rng.below(100) < 30 {
                    let lvl = self.level(c);
                    let amount = round_eur(params::tv_monthly(lvl) * (2 + self.clubs[c].reputation as i64 / 25));
                    self.send_mail(&["president"], Some(c), "Sponsoring", "Proposition de sponsoring", &format!("Un partenaire propose {} pour une saison de visibilité sur le maillot.", Money(amount)), vec![act("Accepter", "sponsor_accept", &amount.to_string()), act("Refuser", "sponsor_refuse", "")]);
                }
            }
        }
    }

    /// Messages d'arrivée d'un club contrôlé (président, directeur sportif, entraîneur).
    pub fn welcome(&mut self, c: ClubIdx) {
        let n = self.clubs[c].name.clone();
        let sq = self.squad(c);
        let avg = sq.iter().map(|&p| self.players[p].gen() as u32).sum::<u32>() / sq.len().max(1) as u32;
        let payroll: i64 = sq.iter().map(|&p| self.players[p].wage).sum::<i64>() * 52;
        self.send_mail(&["president"], Some(c), "Administratif", &format!("Bienvenue à {n}"), &format!("Vous prenez la présidence de {n} ({}). Solde : {} ; masse salariale annuelle : {} ; effectif de {} joueurs (GEN moyen {avg}). La boîte mail rassemble offres, rapports et décisions.", self.division_name(&self.clubs[c].division), Money(self.clubs[c].balance), Money(payroll), sq.len()), vec![act("Voir les finances", "page", "finances")]);
        self.send_mail(&["coach"], Some(c), "Effectif", "Premier rapport d'effectif", &format!("Effectif de {} joueurs, GEN moyen {avg}. Tous disponibles à l'ouverture de la saison.", sq.len()), vec![act("Préparer la composition", "page", "formation")]);
        self.send_mail(&["sporting_director"], Some(c), "Contrats", "Situation des contrats", &format!("{} contrat(s) arrivent à échéance cette saison.", sq.iter().filter(|&&p| self.players[p].contract_end_year <= self.season).count()), vec![act("Ouvrir le marché", "page", "transferts")]);
        self.scouting_mail(c);
    }

    pub fn welcome_all(&mut self) {
        for c in 0..self.clubs.len() {
            if self.clubs[c].controlled && self.clubs[c].kind == 0 {
                self.welcome(c);
            }
        }
    }

    fn scouting_mail(&mut self, c: ClubIdx) {
        let budget = (self.clubs[c].balance / 4).max(0);
        let sq = self.squad(c);
        let mut line_gen = [100u8; 4];
        for &p in &sq {
            let l = self.players[p].pos.line() as usize;
            line_gen[l] = line_gen[l].min(self.players[p].gen());
        }
        let weak = (0..4usize).min_by_key(|&l| line_gen[l]).unwrap_or(1) as u8;
        let mut targets: Vec<PlayerIdx> = (0..self.players.len())
            .filter(|&p| {
                let pl = &self.players[p];
                pl.team == 0 && !pl.retired && pl.pos.line() == weak && pl.gen() > line_gen[weak as usize] + 4 && pl.club != Some(c)
                    && pl.club.is_none_or(|o| !self.clubs[o].controlled && self.clubs[o].country == "MIR")
                    && self.market_value(p) <= budget
            })
            .collect();
        targets.sort_by_key(|&p| (std::cmp::Reverse(self.players[p].gen()), self.players[p].uid.clone()));
        targets.truncate(3);
        if targets.is_empty() {
            return;
        }
        let list: Vec<String> = targets.iter().map(|&p| format!("{} ({}, GEN {}, {})", self.players[p].name, self.players[p].pos.label(), self.players[p].gen(), Money(self.market_value(p)))).collect();
        let acts: Vec<MailAct> = targets.iter().map(|&p| act(&format!("Négocier : {}", self.players[p].name), "scout_open", &self.players[p].uid)).collect();
        self.send_mail(&["sporting_director", "president"], Some(c), "Recrutement", "Rapport de scouting", &format!("Le secteur le plus faible de l'effectif est à renforcer. Cibles dans votre budget : {}.", list.join(" ; ")), acts);
    }
}
