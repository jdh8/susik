//! `serde` support, behind the `serde` feature.
//!
//! A [`Card`] is its display form, `"紅帥"`, and reads back from that or the
//! two ASCII letters.  A [`Hand`] is the sequence of its cards and a
//! [`ColorSet`] that of its colours, so no format has to carry the `u128`,
//! which JSON cannot.  The other types derive their forms.

use crate::{Card, Color, ColorSet, Hand, ParseHandError};
use core::fmt;
use serde::de::{Error, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

impl Serialize for Card {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Card {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct CardVisitor;

        impl Visitor<'_> for CardVisitor {
            type Value = Card;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a card such as 紅帥 or RK")
            }

            fn visit_str<E: Error>(self, s: &str) -> Result<Card, E> {
                s.parse().map_err(E::custom)
            }
        }

        deserializer.deserialize_str(CardVisitor)
    }
}

impl Serialize for Hand {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(*self)
    }
}

impl<'de> Deserialize<'de> for Hand {
    /// Fails on a fifth copy of a card
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut hand = Self::EMPTY;
        for card in Vec::<Card>::deserialize(deserializer)? {
            if !hand.insert(card) {
                return Err(D::Error::custom(ParseHandError::TooMany(card)));
            }
        }
        Ok(hand)
    }
}

impl Serialize for ColorSet {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.iter())
    }
}

impl<'de> Deserialize<'de> for ColorSet {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(Vec::<Color>::deserialize(deserializer)?
            .into_iter()
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use crate::{Card, Color, ColorSet, Hand, Meld};

    #[test]
    fn json_round_trips() {
        let hand: Hand = "帥帥仕.俥.將.卒卒".parse().unwrap();
        let json = serde_json::to_string(&hand).unwrap();
        assert_eq!(
            json,
            r#"["紅帥","紅帥","紅仕","黃俥","綠將","白卒","白卒"]"#
        );
        assert_eq!(serde_json::from_str::<Hand>(&json).unwrap(), hand);

        let card: Card = serde_json::from_str(r#""rk""#).unwrap();
        assert_eq!(card, "紅帥".parse().unwrap());

        let soldiers: ColorSet = [Color::Red, Color::Green, Color::White]
            .into_iter()
            .collect();
        for meld in [
            Meld::Pair(card),
            Meld::Court(Color::Yellow),
            Meld::Soldiers(soldiers),
        ] {
            let json = serde_json::to_string(&meld).unwrap();
            assert_eq!(serde_json::from_str::<Meld>(&json).unwrap(), meld, "{json}");
        }
        assert_eq!(
            serde_json::to_string(&Meld::Soldiers(soldiers)).unwrap(),
            r#"{"Soldiers":["Red","Green","White"]}"#
        );
    }

    #[test]
    fn a_fifth_copy_is_rejected() {
        let err = serde_json::from_str::<Hand>(r#"["RK","RK","RK","RK","RK"]"#).unwrap_err();
        assert!(err.to_string().contains("more than four"), "{err}");
        assert!(serde_json::from_str::<Card>(r#""紅""#).is_err());
    }
}
