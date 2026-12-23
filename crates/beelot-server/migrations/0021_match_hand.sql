-- The cards of each round of a finished match a signed-in player took part in (US-276), so that they can replay it: the
-- tricks and their winners, the trump, the taker's seat and the direction of play, with no name or account. Deleted with
-- the match, after 90 days, and once no account is left in the match.
CREATE TABLE match_hand (
    match_id    UUID     NOT NULL,
    round_index INTEGER  NOT NULL,
    record      LONGTEXT NOT NULL,
    PRIMARY KEY (match_id, round_index),
    CONSTRAINT match_hand_match_fk FOREIGN KEY (match_id) REFERENCES match_record (id) ON DELETE CASCADE
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4;
