-- A rating per season (US-230): the same Glicko-2 rating as `rating`, but started afresh each calendar quarter (UTC) from the
-- matches that ended in it. `season` is `2026-Q4`.
CREATE TABLE season_rating (
    season     CHAR(7)     NOT NULL,
    account_id UUID        NOT NULL,
    variant    VARCHAR(16) NOT NULL,
    rating     DOUBLE      NOT NULL,
    deviation  DOUBLE      NOT NULL,
    volatility DOUBLE      NOT NULL,
    matches    INTEGER     NOT NULL,
    updated_at DATETIME(6) NOT NULL,
    PRIMARY KEY (season, account_id, variant),
    INDEX season_rating_board_idx (season, variant, rating, matches),
    INDEX season_rating_account_idx (account_id),
    CONSTRAINT season_rating_account_fk FOREIGN KEY (account_id) REFERENCES account (id) ON DELETE CASCADE
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4;
