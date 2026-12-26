//! Dettes des clubs (V0.10) : montant repris du fichier Osiris quand il est renseigné, sinon généré à partir de la division,
//! de la réputation, du stade et des revenus estimés. Barèmes et créanciers fictifs, PROVISOIRES.

use crate::model::*;
use crate::params;
use crate::world::World;
use fws_core::{Money, WorldDay};
use fws_rng::WorldSeed;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Payment {
    pub day: i64,
    pub principal: i64,
    pub interest: i64,
    /// « échéance », « anticipé » ou « impayé ».
    pub kind: String,
}

/// Montants en centimes, toujours arrondis à l'euro.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Debt {
    pub id: u32,
    pub creditor: String,
    pub purpose: String,
    pub initial: i64,
    pub remaining: i64,
    /// Taux annuel en points de base (150 = 1,5 %).
    pub rate_bp: i64,
    pub monthly: i64,
    pub start: i64,
    pub paid_principal: i64,
    pub paid_interest: i64,
    /// Échéances impayées consécutives.
    pub missed: u8,
    pub from_file: bool,
    pub history: Vec<Payment>,
}

impl Debt {
    pub fn months_left(&self) -> i64 {
        if self.monthly <= 0 { 0 } else { (self.remaining + self.monthly - 1) / self.monthly }
    }
    pub fn next_interest(&self) -> i64 {
        round_eur((self.remaining as i128 * self.rate_bp as i128 / 120_000) as i64)
    }
}

const CREDITORS: [&str; 6] = ["Banque Nationale de Miréva", "Crédit Maritime Mirévéen", "Fonds Sportif d'Investissement", "Caisse des Territoires", "Union Bancaire du Sud", "Obligataires du club"];

/// Revenus mensuels estimés du club (télévision, partenaires, abonnements, billetterie).
pub fn monthly_revenue(w: &World, c: ClubIdx) -> i64 {
    let cl = &w.clubs[c];
    let lvl = w.level(c);
    let tv = params::tv_monthly(lvl);
    let rep = cl.reputation as i64;
    let price = params::ticket_price(lvl);
    tv + tv * rep / 150 + tv * rep / 400 + cl.capacity as i64 * price * 3 / 10 + cl.capacity as i64 * (35 + rep * 6 / 10).min(100) / 100 * price * 8 / 10 * 3 / 2
}

impl World {
    pub(crate) fn add_debt(&mut self, c: ClubIdx, creditor: &str, purpose: &str, amount: i64, rate_bp: i64, months: i64, from_file: bool) {
        let amount = round_eur(amount);
        let id = self.clubs[c].debts.iter().map(|d| d.id).max().unwrap_or(0) + 1;
        let monthly = round_eur((amount + months - 1) / months.max(1)).max(100);
        let start = self.day;
        self.clubs[c].debts.push(Debt { id, creditor: creditor.into(), purpose: purpose.into(), initial: amount, remaining: amount, rate_bp, monthly, start, paid_principal: 0, paid_interest: 0, missed: 0, from_file, history: vec![] });
    }

    /// Dette initiale d'un club de Miréva. `file` : dette du fichier en euros (0 = non renseignée).
    pub(crate) fn init_debt(&mut self, c: ClubIdx, file: i64) {
        if !self.clubs[c].debts.is_empty() || self.clubs[c].country != "MIR" {
            return;
        }
        let mut rng = WorldSeed(self.seed).stream(&format!("debts/{}", self.clubs[c].uid));
        if file > 0 {
            self.add_debt(c, "Consortium bancaire (créancier non précisé dans le fichier)", "Dette inscrite dans le fichier Osiris", file * 100, 150, 600, true);
            return;
        }
        let rev = monthly_revenue(self, c);
        // Environ un club sur cinq n'a pas de dette ; les autres doivent 3 à 14 mois de revenus.
        if rng.below(5) == 0 {
            return;
        }
        let infra = rev * (2 + rng.below(7) as i64);
        let months = 84 + 12 * rng.below(9) as i64;
        let rate = 200 + 25 * rng.below(9) as i64;
        let who = CREDITORS[rng.below(4) as usize];
        self.add_debt(c, who, if self.clubs[c].capacity > 20_000 { "Modernisation du stade" } else { "Rénovation des installations" }, infra, rate, months, false);
        if rng.below(2) == 0 {
            let cash = rev * (1 + rng.below(3) as i64) / 2;
            self.add_debt(c, CREDITORS[4 + rng.below(2) as usize], "Trésorerie et recrutement", cash, 350 + 25 * rng.below(9) as i64, 36, false);
        }
    }

    /// Échéance du 1er du mois : intérêts puis capital. Impayé si le solde ne suffit pas.
    pub(crate) fn debts_monthly(&mut self) {
        let day = self.day;
        for c in 0..self.clubs.len() {
            for k in 0..self.clubs[c].debts.len() {
                let d = self.clubs[c].debts[k].clone();
                if d.remaining <= 0 || day <= d.start {
                    continue;
                }
                let interest = d.next_interest();
                let principal = self.debt_principal(c, &d);
                let mut kind = "échéance";
                if self.clubs[c].balance >= interest + principal {
                    self.pay(c, -interest, "interets_dette", &format!("Intérêts : {}", d.creditor));
                    self.pay(c, -principal, "remboursement_dette", &format!("Remboursement : {}", d.creditor));
                    let x = &mut self.clubs[c].debts[k];
                    x.remaining -= principal;
                    x.paid_principal += principal;
                    x.paid_interest += interest;
                    x.missed = 0;
                } else {
                    // Impayé : la mensualité s'ajoute à la dette avec une pénalité de 2 %.
                    kind = "impayé";
                    let x = &mut self.clubs[c].debts[k];
                    x.remaining += interest + round_eur(principal / 50);
                    x.missed += 1;
                    let (missed, name) = (x.missed, self.clubs[c].name.clone());
                    if self.clubs[c].controlled {
                        self.send_mail(&["president", "sporting_director"], Some(c), "Finances", &format!("Échéance impayée : {}", d.creditor), &format!("Le solde de {name} ne couvre pas la mensualité de {}. Une pénalité de 2 % s'ajoute à la dette. Au troisième impayé consécutif, la MFA interdit le recrutement pendant 60 jours.", Money(interest + principal)), vec![crate::deals::MailAct { label: "Voir les dettes".into(), kind: "page".into(), arg: "finances".into() }]);
                    }
                    if missed % 3 == 0 {
                        self.clubs[c].transfer_ban_until = self.clubs[c].transfer_ban_until.max(day + 60);
                        self.news("Clubs", &format!("{name} : trois échéances impayées"), "Le club est interdit de recrutement pendant 60 jours.");
                    }
                }
                let x = &mut self.clubs[c].debts[k];
                x.history.push(Payment { day, principal: if kind == "impayé" { 0 } else { principal }, interest: if kind == "impayé" { 0 } else { interest }, kind: kind.into() });
                if x.history.len() > 60 {
                    x.history.remove(0);
                }
                if x.remaining == 0 {
                    let t = format!("{} a fini de rembourser {}", self.clubs[c].name, d.creditor);
                    self.news("Clubs", &t, &format!("Montant initial : {}.", Money(d.initial)));
                }
            }
        }
    }

    /// Remboursement anticipé décidé par le président.
    pub fn repay_debt(&mut self, c: ClubIdx, id: u32, euros: i64) -> Result<String, String> {
        let k = self.clubs[c].debts.iter().position(|d| d.id == id).ok_or("dette inconnue")?;
        let amount = (euros * 100).min(self.clubs[c].debts[k].remaining);
        if amount <= 0 {
            return Err("montant positif attendu, sur une dette non soldée".into());
        }
        if amount > self.clubs[c].balance {
            return Err(format!("le solde du club ({}) ne couvre pas ce remboursement", Money(self.clubs[c].balance)));
        }
        let who = self.clubs[c].debts[k].creditor.clone();
        self.pay(c, -amount, "remboursement_dette", &format!("Remboursement anticipé : {who}"));
        let day = self.day;
        let d = &mut self.clubs[c].debts[k];
        d.remaining -= amount;
        d.paid_principal += amount;
        d.history.push(Payment { day, principal: amount, interest: 0, kind: "anticipé".into() });
        Ok(format!("{} remboursés à {who}. Reste dû : {}.", Money(amount), Money(d.remaining)))
    }

    /// Date de la prochaine échéance (1er du mois suivant).
    pub fn next_due(&self) -> String {
        let c = WorldDay(self.day).to_civil();
        let (y, m) = if c.month == 12 { (c.year + 1, 1) } else { (c.year, c.month + 1) };
        format!("{y:04}-{m:02}-01")
    }
}
