/// Rule violations reported by the engine. The `Display` text is the kebab-case code, never
/// English: the server maps each code to its message.
#[derive(thiserror::Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameError {
    #[error("not-your-turn")]
    NotYourTurn,
    #[error("illegal-card")]
    IllegalCard,
    #[error("round-ended")]
    RoundEnded,
    #[error("no-completed-trick")]
    NoCompletedTrick,
    #[error("contract-only-in-contree")]
    ContractOnlyInContree,
    #[error("trump-choice-only-in-classic")]
    TrumpChoiceOnlyInClassic,
    #[error("auction-ended")]
    AuctionEnded,
    #[error("must-take-upturned-suit")]
    MustTakeUpturnedSuit,
    #[error("must-choose-another-suit")]
    MustChooseAnotherSuit,
    #[error("invalid-bid")]
    InvalidBid,
    #[error("bid-too-low")]
    BidTooLow,
    #[error("coinche-not-allowed")]
    CoincheNotAllowed,
    #[error("all-trumps-not-played")]
    AllTrumpsNotPlayed,
    #[error("dealer-must-choose-trump")]
    DealerMustChooseTrump,
    #[error("recontra-not-allowed")]
    RecontraNotAllowed,
    #[error("must-choose")]
    MustChoose,
    #[error("bidding-closed")]
    BiddingClosed,
    /// Coiffeur (US-221): the team has already played this cell.
    #[error("cell-filled")]
    CellFilled,
    /// Coiffeur: the play is not the cell's contract.
    #[error("play-does-not-fit-cell")]
    PlayDoesNotFitCell,
    #[error("coiffeur-choice-only-in-coiffeur")]
    CoiffeurChoiceOnlyInCoiffeur,
    /// Differenzler (US-222).
    #[error("prediction-only-in-differenzler")]
    PredictionOnlyInDifferenzler,
    /// Differenzler: more than the 157 points of a deal.
    #[error("prediction-too-high")]
    PredictionTooHigh,
    /// Moroccan Belote's "الفورص" (US-225): the upturned card is a jack and the first player must take it.
    #[error("forced-take")]
    ForcedTake,
}

impl GameError {
    /// A stable kebab-case code, safe to send to clients.
    pub fn code(&self) -> &'static str {
        match self {
            GameError::NotYourTurn => "not-your-turn",
            GameError::IllegalCard => "illegal-card",
            GameError::RoundEnded => "round-ended",
            GameError::NoCompletedTrick => "no-completed-trick",
            GameError::ContractOnlyInContree => "contract-only-in-contree",
            GameError::TrumpChoiceOnlyInClassic => "trump-choice-only-in-classic",
            GameError::AuctionEnded => "auction-ended",
            GameError::MustTakeUpturnedSuit => "must-take-upturned-suit",
            GameError::MustChooseAnotherSuit => "must-choose-another-suit",
            GameError::InvalidBid => "invalid-bid",
            GameError::BidTooLow => "bid-too-low",
            GameError::CoincheNotAllowed => "coinche-not-allowed",
            GameError::AllTrumpsNotPlayed => "all-trumps-not-played",
            GameError::DealerMustChooseTrump => "dealer-must-choose-trump",
            GameError::RecontraNotAllowed => "recontra-not-allowed",
            GameError::MustChoose => "must-choose",
            GameError::BiddingClosed => "bidding-closed",
            GameError::CellFilled => "cell-filled",
            GameError::PlayDoesNotFitCell => "play-does-not-fit-cell",
            GameError::CoiffeurChoiceOnlyInCoiffeur => "coiffeur-choice-only-in-coiffeur",
            GameError::PredictionOnlyInDifferenzler => "prediction-only-in-differenzler",
            GameError::PredictionTooHigh => "prediction-too-high",
            GameError::ForcedTake => "forced-take",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::GameError::{self, *};

    #[test]
    fn display_is_the_code_for_every_variant() {
        let all: [GameError; 23] = [
            NotYourTurn,
            IllegalCard,
            RoundEnded,
            NoCompletedTrick,
            ContractOnlyInContree,
            TrumpChoiceOnlyInClassic,
            AuctionEnded,
            MustTakeUpturnedSuit,
            MustChooseAnotherSuit,
            InvalidBid,
            BidTooLow,
            CoincheNotAllowed,
            AllTrumpsNotPlayed,
            DealerMustChooseTrump,
            RecontraNotAllowed,
            MustChoose,
            BiddingClosed,
            CellFilled,
            PlayDoesNotFitCell,
            CoiffeurChoiceOnlyInCoiffeur,
            PredictionOnlyInDifferenzler,
            PredictionTooHigh,
            ForcedTake,
        ];
        for e in all {
            assert_eq!(e.to_string(), e.code());
        }
    }
}
