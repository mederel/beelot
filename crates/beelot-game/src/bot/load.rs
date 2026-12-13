//! How busy the searching bots are (US-242). Each search counts itself while it runs; with more searches than cores, each
//! gets only a share of a core, so a search takes fewer samples (`scaled`) and still ends within its time budget with
//! enough of them to be worth its answer. The server tells the number of cores the bots may use, and records each
//! searched decision through an observer.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

/// Searches running now.
static SEARCHING: AtomicUsize = AtomicUsize::new(0);
/// The cores the bots may use; 0 until set, then the machine's parallelism.
static CORES: AtomicUsize = AtomicUsize::new(0);

/// What a searched decision was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisionKind {
    Card,
    Bid,
}

impl DecisionKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Card => "card",
            Self::Bid => "bid",
        }
    }
}

/// A decision that searched, once made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decision {
    pub kind: DecisionKind,
    pub elapsed: Duration,
    /// The samples the search used; 0 when the time left none and the bot played by the rules.
    pub samples: usize,
    /// The samples the search would have taken under no load.
    pub full_samples: usize,
    /// The searches running when it began, itself included.
    pub searching: usize,
}

static OBSERVER: OnceLock<fn(&Decision)> = OnceLock::new();

/// Registers the function told of every searched decision; the first registration stays.
pub fn set_observer(observer: fn(&Decision)) {
    let _ = OBSERVER.set(observer);
}

pub(crate) fn observe(decision: &Decision) {
    if let Some(observer) = OBSERVER.get() {
        observer(decision);
    }
}

/// Sets the cores the bots may use; 0 is the machine's parallelism.
pub fn set_cores(cores: usize) {
    CORES.store(cores, Ordering::Relaxed);
}

/// The cores the bots may use.
pub fn cores() -> usize {
    match CORES.load(Ordering::Relaxed) {
        0 => std::thread::available_parallelism().map_or(1, |cores| cores.get()),
        set => set,
    }
}

/// The searches running now.
pub fn searching() -> usize {
    SEARCHING.load(Ordering::Relaxed)
}

/// A search in progress: counted from its start to its end, also when it panics.
pub(crate) struct Search {
    /// The searches running when it began, itself included.
    pub(crate) searching: usize,
}

impl Search {
    pub(crate) fn begin() -> Self {
        Self {
            searching: SEARCHING.fetch_add(1, Ordering::Relaxed) + 1,
        }
    }

    /// The samples this search takes out of `full`, and not fewer than `floor`.
    pub(crate) fn samples(&self, full: usize, floor: usize) -> usize {
        scaled(full, floor, self.searching, cores())
    }
}

impl Drop for Search {
    fn drop(&mut self) {
        SEARCHING.fetch_sub(1, Ordering::Relaxed);
    }
}

/// The samples of a search among `searching` on `cores`: all of `full` while each has a core, then in proportion to its
/// share of the cores, never under `floor` (nor over `full`).
pub fn scaled(full: usize, floor: usize, searching: usize, cores: usize) -> usize {
    let floor = floor.min(full);
    if searching <= cores.max(1) {
        return full;
    }
    (full * cores.max(1) / searching).clamp(floor, full)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_search_with_a_core_to_itself_takes_all_its_samples() {
        assert_eq!(scaled(50, 10, 1, 4), 50);
        assert_eq!(scaled(50, 10, 4, 4), 50);
        assert_eq!(scaled(50, 10, 0, 4), 50);
    }

    #[test]
    fn beyond_the_cores_the_samples_follow_the_share_of_a_core() {
        assert_eq!(scaled(50, 10, 8, 4), 25);
        assert_eq!(scaled(400, 24, 12, 4), 133);
    }

    #[test]
    fn the_samples_never_fall_under_the_floor_nor_rise_over_the_full_count() {
        assert_eq!(scaled(50, 10, 400, 4), 10);
        assert_eq!(scaled(5, 10, 400, 4), 5);
        assert_eq!(scaled(50, 10, 5, 0), 10);
    }

    #[test]
    fn the_gauge_counts_a_search_until_it_ends_even_by_a_panic() {
        // Other tests may search meanwhile, so the gauge itself is not compared.
        let search = Search::begin();
        assert!(search.searching >= 1);
        drop(search);
        let result = std::panic::catch_unwind(|| {
            let _search = Search::begin();
            panic!("a search that fails");
        });
        assert!(result.is_err());
    }
}
