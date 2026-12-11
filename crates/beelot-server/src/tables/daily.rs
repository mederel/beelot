//! The daily deal (US-150): one deal a day (UTC), the same for everyone, drawn from the date and a server secret so it
//! cannot be known in advance. A signed-in player plays it once; the score of that one round is what is ranked.

use beelot_game::Variant;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use time::Date;

pub use beelot_table::DailyResult;

/// The seed of a day's cards and first dealer: a keyed hash of the date, so the same date and secret always give the
/// same deal and nobody without the secret can work it out.
pub fn deal_seed(secret: &str, day: Date) -> i64 {
    keyed_hash(secret, b"beelot-daily-deal:", day)
}

/// The seed of the bots' playing styles on a day (US-239), the same for everyone. It has its own label, so the cards
/// say nothing of the styles.
pub fn style_seed(secret: &str, day: Date) -> i64 {
    keyed_hash(secret, b"beelot-daily-styles:", day)
}

fn keyed_hash(secret: &str, label: &[u8], day: Date) -> i64 {
    let mut mac =
        Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("a key of any length is accepted");
    mac.update(label);
    mac.update(day.to_string().as_bytes());
    let digest = mac.finalize().into_bytes();
    i64::from_be_bytes(digest[..8].try_into().expect("a digest holds eight bytes"))
}

/// The variant alternates with the days: Belote one day, Contrée the next.
pub fn variant_of(day: Date) -> Variant {
    if day.to_julian_day() % 2 == 0 {
        Variant::Classic
    } else {
        Variant::Contree
    }
}

/// The rank of each score of a list sorted from the best: equal scores share a rank.
pub fn ranks(scores: &[i32]) -> Vec<i64> {
    let mut ranks: Vec<i64> = Vec::with_capacity(scores.len());
    for (index, score) in scores.iter().enumerate() {
        let rank = match index.checked_sub(1) {
            Some(previous) if scores[previous] == *score => ranks[previous],
            _ => index as i64 + 1,
        };
        ranks.push(rank);
    }
    ranks
}

#[cfg(test)]
mod tests {
    use time::macros::date;

    use super::*;

    #[test]
    fn the_same_day_and_secret_give_the_same_deal() {
        let day = date!(2026 - 11 - 13);
        assert_eq!(deal_seed("a secret", day), deal_seed("a secret", day));
    }

    #[test]
    fn two_days_or_two_secrets_give_two_deals() {
        let day = date!(2026 - 11 - 13);
        assert_ne!(
            deal_seed("a secret", day),
            deal_seed("a secret", date!(2026 - 11 - 14))
        );
        assert_ne!(deal_seed("a secret", day), deal_seed("another", day));
    }

    #[test]
    fn the_style_seed_is_not_the_deal_seed() {
        let day = date!(2026 - 11 - 13);
        assert_eq!(style_seed("a secret", day), style_seed("a secret", day));
        assert_ne!(style_seed("a secret", day), deal_seed("a secret", day));
    }

    #[test]
    fn the_variant_alternates_day_after_day() {
        let mut day = date!(2026 - 11 - 13);
        let mut previous = variant_of(day);
        for _ in 0..10 {
            day = day.next_day().unwrap();
            let variant = variant_of(day);
            assert_ne!(variant, previous);
            previous = variant;
        }
    }

    #[test]
    fn equal_scores_share_a_rank() {
        assert_eq!(ranks(&[162, 140, 140, 90]), vec![1, 2, 2, 4]);
        assert_eq!(ranks(&[]), Vec::<i64>::new());
    }
}
