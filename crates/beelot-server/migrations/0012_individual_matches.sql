-- Individual matches (US-222): no team, a total and a place per seat, and each seat's prediction and points per deal.
ALTER TABLE match_record MODIFY winning_team VARCHAR(16);
ALTER TABLE match_seat
    MODIFY team VARCHAR(16),
    ADD COLUMN score INTEGER,
    ADD COLUMN place INTEGER;
ALTER TABLE match_round MODIFY declaring_team VARCHAR(16);

CREATE TABLE match_round_seat (
    match_id    UUID    NOT NULL,
    round_index INTEGER NOT NULL,
    position    INTEGER NOT NULL,
    prediction  INTEGER NOT NULL,
    points      INTEGER NOT NULL,
    PRIMARY KEY (match_id, round_index, position),
    CONSTRAINT match_round_seat_match_fk FOREIGN KEY (match_id) REFERENCES match_record (id) ON DELETE CASCADE
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4;
