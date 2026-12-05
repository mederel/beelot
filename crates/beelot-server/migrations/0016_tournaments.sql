-- Tournaments (US-232, part 2): a club's single-elimination bracket of pairs.

CREATE TABLE tournament (
    id            UUID        NOT NULL PRIMARY KEY,
    club_id       UUID        NOT NULL,
    name          VARCHAR(30) NOT NULL,
    starts_at     DATETIME(6) NOT NULL,
    -- open, running, finished or cancelled
    status        VARCHAR(10) NOT NULL,
    champion_seed INTEGER,
    created_at    DATETIME(6) NOT NULL,
    INDEX tournament_club_idx (club_id, starts_at),
    INDEX tournament_due_idx (status, starts_at),
    CONSTRAINT tournament_club_fk FOREIGN KEY (club_id) REFERENCES club (id) ON DELETE CASCADE
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4;

-- A pair: the captain registered, the partner was named. The seed is set when the tournament starts.
CREATE TABLE tournament_entry (
    tournament_id UUID        NOT NULL,
    captain       UUID        NOT NULL,
    partner       UUID        NOT NULL,
    registered_at DATETIME(6) NOT NULL,
    seed          INTEGER,
    PRIMARY KEY (tournament_id, captain),
    CONSTRAINT tournament_entry_partner_unique UNIQUE (tournament_id, partner),
    INDEX tournament_entry_seed_idx (tournament_id, seed),
    INDEX tournament_entry_captain_idx (captain),
    INDEX tournament_entry_partner_idx (partner),
    CONSTRAINT tournament_entry_tournament_fk FOREIGN KEY (tournament_id) REFERENCES tournament (id) ON DELETE CASCADE,
    CONSTRAINT tournament_entry_captain_fk FOREIGN KEY (captain) REFERENCES account (id) ON DELETE CASCADE,
    CONSTRAINT tournament_entry_partner_fk FOREIGN KEY (partner) REFERENCES account (id) ON DELETE CASCADE
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4;

-- A match of the bracket; a seed is null until that side is known, and `match_id` is the recorded match.
CREATE TABLE tournament_match (
    tournament_id UUID    NOT NULL,
    round_no      INTEGER NOT NULL,
    slot          INTEGER NOT NULL,
    seed_a        INTEGER,
    seed_b        INTEGER,
    winner_seed   INTEGER,
    match_id      UUID,
    PRIMARY KEY (tournament_id, round_no, slot),
    CONSTRAINT tournament_match_tournament_fk FOREIGN KEY (tournament_id) REFERENCES tournament (id) ON DELETE CASCADE
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4;
