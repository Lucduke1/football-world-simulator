//! Mandats (V0.10) : une même personne peut diriger plusieurs clubs et organisations à la fois.
//! Chaque mandat = un rôle sur une entité (club, sélection nationale, MFA…). Les droits sont vérifiés ici, côté moteur.

use crate::model::*;
use crate::world::World;
use serde::{Deserialize, Serialize};

pub const MFA: &str = "MFA";
pub const CLUB_ROLES: [&str; 3] = ["president", "sporting_director", "coach"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mandate {
    pub id: u32,
    pub role: String,
    /// uid du club ou de la sélection, « MFA » pour les organisations.
    pub entity: String,
    pub since: i64,
}

pub fn role_name(r: &str) -> &'static str {
    match r {
        "mfa" => "Directeur de la MFA",
        "president" => "Président",
        "sporting_director" => "Directeur sportif",
        "coach" => "Entraîneur",
        "national_coach" => "Sélectionneur",
        "efl_manager" => "EFL Manager",
        _ => "Observateur",
    }
}

impl World {
    pub fn holds(&self, role: &str) -> bool {
        self.mandates.iter().any(|m| m.role == role)
    }

    /// Vrai si la personne tient l'un de ces rôles sur cette entité.
    pub fn can(&self, c: ClubIdx, roles: &[&str]) -> bool {
        let u = &self.clubs[c].uid;
        self.mandates.iter().any(|m| &m.entity == u && roles.contains(&m.role.as_str()))
    }
    pub fn need(&self, c: ClubIdx, roles: &[&str]) -> Result<(), String> {
        if self.can(c, roles) {
            return Ok(());
        }
        let r: Vec<&str> = roles.iter().map(|r| role_name(r)).collect();
        Err(format!("action réservée à : {} de {}", r.join(", "), self.clubs[c].name))
    }
    pub fn need_role(&self, role: &str) -> Result<(), String> {
        if self.holds(role) { Ok(()) } else { Err(format!("action réservée : {}", role_name(role))) }
    }

    fn sync_control(&mut self) {
        for c in 0..self.clubs.len() {
            self.clubs[c].controlled = self.mandates.iter().any(|m| m.entity == self.clubs[c].uid);
        }
    }

    pub fn add_mandate(&mut self, role: &str, entity: &str) -> Result<String, String> {
        let entity = if matches!(role, "mfa" | "efl_manager") { MFA } else { entity };
        if self.mandates.iter().any(|m| m.role == role && m.entity == entity) {
            return Err("vous occupez déjà cette fonction".into());
        }
        let label = match role {
            "mfa" | "efl_manager" => "MFA".to_string(),
            r => {
                let c = self.clubs.iter().position(|c| c.uid == entity).ok_or("entité inconnue")?;
                let ok = if r == "national_coach" { self.clubs[c].kind == KIND_NATION } else { CLUB_ROLES.contains(&r) && self.clubs[c].kind == 0 && self.clubs[c].country == "MIR" };
                if !ok {
                    return Err("cette fonction n'existe pas pour cette entité (clubs de Miréva et sélections nationales)".into());
                }
                self.clubs[c].name.clone()
            }
        };
        let first = !self.mandates.iter().any(|m| m.entity == entity);
        let id = self.mandates.iter().map(|m| m.id).max().unwrap_or(0) + 1;
        self.mandates.push(Mandate { id, role: role.into(), entity: entity.into(), since: self.day });
        self.sync_control();
        if let Some(c) = self.clubs.iter().position(|c| c.uid == entity) {
            if self.clubs[c].kind == KIND_NATION {
                self.welcome_nation(c);
            } else if first {
                self.welcome(c);
            }
        }
        Ok(format!("{} : {label}.", role_name(role)))
    }

    pub fn remove_mandate(&mut self, id: u32) -> Result<String, String> {
        let i = self.mandates.iter().position(|m| m.id == id).ok_or("mandat inconnu")?;
        if self.mandates.len() == 1 {
            return Err("gardez au moins une responsabilité".into());
        }
        let m = self.mandates.remove(i);
        self.sync_control();
        if let Some(c) = self.clubs.iter().position(|c| c.uid == m.entity) {
            if !self.clubs[c].controlled {
                // Les négociations ouvertes au nom de ce club s'arrêtent ; il est de nouveau géré par l'IA.
                for d in self.deals.iter_mut().filter(|d| d.me == c && d.stage < crate::deals::STAGE_DONE) {
                    d.stage = crate::deals::STAGE_REJECTED;
                }
                let players = &self.players;
                self.listed.retain(|(p, _)| players[*p].club != Some(c));
            }
        }
        if m.role == "mfa" && !self.holds("mfa") {
            self.mfa_autopilot();
        }
        Ok(format!("Vous quittez la fonction : {}.", role_name(&m.role)))
    }

    /// Remplace tous les mandats (choix à la création de la partie).
    pub fn set_mandates(&mut self, list: &[(String, String)]) -> Result<(), String> {
        if list.is_empty() {
            return Err("choisissez au moins une responsabilité".into());
        }
        let old = std::mem::take(&mut self.mandates);
        self.mails.clear();
        for (role, entity) in list {
            if let Err(e) = self.add_mandate(role, entity) {
                self.mandates = old;
                self.sync_control();
                return Err(e);
            }
        }
        Ok(())
    }

    /// Sans mandat à la MFA, l'institution décide seule : les mouvements proposés sont validés d'office.
    pub fn mfa_autopilot(&mut self) -> bool {
        if self.holds("mfa") || self.proposed.is_none() {
            return false;
        }
        let mut swaps: Vec<(String, String)> = vec![];
        // Un club sans licence est remplacé par le premier club licencié de son groupe.
        for v in self.movement_views().iter().filter(|v| v.up && !v.licence) {
            if let Some((u, _)) = v.alternatives.iter().find(|(u, _)| self.clubs[self.idx(u)].licence && !swaps.iter().any(|s| &s.1 == u)) {
                swaps.push((v.club_uid.clone(), u.clone()));
            }
        }
        self.validate_promotions(&swaps).is_ok()
    }

    /// Mandats d'origine : présidence des clubs contrôlés, MFA et EFL Manager.
    pub(crate) fn default_mandates(&mut self) {
        if !self.mandates.is_empty() {
            return;
        }
        let mut id = 0;
        let mut push = |role: &str, entity: String, day: i64, v: &mut Vec<Mandate>| {
            id += 1;
            v.push(Mandate { id, role: role.into(), entity, since: day });
        };
        let mut v = vec![];
        for c in self.clubs.iter().filter(|c| c.controlled) {
            push("president", c.uid.clone(), self.day, &mut v);
        }
        push("mfa", MFA.into(), self.day, &mut v);
        push("efl_manager", MFA.into(), self.day, &mut v);
        self.mandates = v;
    }
}
