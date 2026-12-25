//! Enveloppe d'événement et ordre déterministe des événements simultanés (§119).

use crate::WorldDay;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

/// Clé d'idempotence : identifie un événement de façon unique et stable.
/// Rejouer un jour produit les mêmes clés, donc aucun doublon.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EventKey(pub String);

impl EventKey {
    /// Construit une clé lisible : `<jour>/<nature>/<entité>[/<suffixe>]`.
    pub fn new(day: WorldDay, kind: &str, entity: &str, suffix: Option<&str>) -> Self {
        match suffix {
            Some(s) => EventKey(format!("{}/{kind}/{entity}/{s}", day.0)),
            None => EventKey(format!("{}/{kind}/{entity}", day.0)),
        }
    }
}

/// Priorité de traitement au sein d'un même jour : plus petit = traité avant.
/// Les valeurs concrètes par type d'événement seront fixées avec leurs modules
/// et documentées ; changer l'ordre change les résultats (audit, « L'ordonnanceur central »).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Priority(pub u16);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventEnvelope {
    pub key: EventKey,
    pub day: WorldDay,
    pub priority: Priority,
    pub kind: String,
    /// Identifiant stable de l'entité principale (club, joueur…), pour l'ordre et les index.
    pub entity_uid: String,
    pub payload_json: String,
}

impl EventEnvelope {
    /// Ordre total et déterministe : jour, puis priorité, puis entité, puis clé.
    /// Jamais l'ordre d'insertion, jamais l'ordre d'une table de hachage.
    pub fn deterministic_cmp(&self, other: &Self) -> Ordering {
        (self.day, self.priority, &self.entity_uid, &self.key).cmp(&(
            other.day,
            other.priority,
            &other.entity_uid,
            &other.key,
        ))
    }
}

/// Trie une liste d'événements selon l'ordre déterministe.
pub fn sort_deterministic(events: &mut [EventEnvelope]) {
    events.sort_by(EventEnvelope::deterministic_cmp);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(day: i64, prio: u16, entity: &str) -> EventEnvelope {
        EventEnvelope {
            key: EventKey::new(WorldDay(day), "test", entity, None),
            day: WorldDay(day),
            priority: Priority(prio),
            kind: "test".into(),
            entity_uid: entity.into(),
            payload_json: "{}".into(),
        }
    }

    #[test]
    fn order_does_not_depend_on_insertion_order() {
        let base = vec![
            ev(3, 10, "b"),
            ev(1, 50, "a"),
            ev(3, 10, "a"),
            ev(3, 5, "z"),
            ev(2, 0, "c"),
        ];
        let mut expected = base.clone();
        sort_deterministic(&mut expected);
        // Toutes les rotations de l'entrée donnent le même ordre final.
        for r in 0..base.len() {
            let mut v = base.clone();
            v.rotate_left(r);
            v.reverse();
            sort_deterministic(&mut v);
            assert_eq!(v, expected);
        }
        let keys: Vec<_> = expected
            .iter()
            .map(|e| (e.day.0, e.priority.0, e.entity_uid.as_str()))
            .collect();
        assert_eq!(
            keys,
            vec![
                (1, 50, "a"),
                (2, 0, "c"),
                (3, 5, "z"),
                (3, 10, "a"),
                (3, 10, "b")
            ]
        );
    }

    #[test]
    fn keys_are_stable() {
        assert_eq!(
            EventKey::new(WorldDay(42), "match", "imperial-origin", Some("goal-1")).0,
            "42/match/imperial-origin/goal-1"
        );
    }
}
