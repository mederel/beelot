-- Seasonal leaderboards (US-230): each account's Glicko-2 rating per variant and per season (a calendar quarter in UTC,
-- written `2026-Q4`). A season's rating starts again from a new player's; the all-time `rating` goes on beside it.
CREATE TABLE season_rating (
    account_id UUID        NOT NULL,
    season     CHAR(7)     NOT NULL,
    variant    VARCHAR(16) NOT NULL,
    rating     DOUBLE      NOT NULL,
    deviation  DOUBLE      NOT NULL,
    volatility DOUBLE      NOT NULL,
    matches    INTEGER     NOT NULL,
    updated_at DATETIME(6) NOT NULL,
    PRIMARY KEY (account_id, season, variant),
    INDEX season_rating_board_idx (season, variant, rating, matches),
    CONSTRAINT season_rating_account_fk FOREIGN KEY (account_id) REFERENCES account (id) ON DELETE CASCADE
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4;
