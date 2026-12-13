-- The costly cards of the rounds a signed-in player played alone against bots (US-243), for their progress chart.

-- One row per analysed round, with or without a costly card: the rounds are the rate's denominator. `complete` is
-- false when the analysis's time budget ran out before every card was examined.
CREATE TABLE mistake_round (
    id          BIGINT      NOT NULL AUTO_INCREMENT PRIMARY KEY,
    account_id  UUID        NOT NULL,
    variant     VARCHAR(16) NOT NULL,
    played_at   DATETIME(6) NOT NULL,
    complete    BOOLEAN     NOT NULL,
    costly_count INT        NOT NULL,
    INDEX mistake_round_account_idx (account_id, played_at),
    CONSTRAINT mistake_round_account_fk FOREIGN KEY (account_id) REFERENCES account (id) ON DELETE CASCADE
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4;

-- One row per costly card: where it was played, the points it cost and why the better card was better.
CREATE TABLE mistake_card (
    round_id    BIGINT      NOT NULL,
    trick       TINYINT     NOT NULL,
    position    TINYINT     NOT NULL,
    points_lost INT         NOT NULL,
    reason      VARCHAR(32) NOT NULL,
    PRIMARY KEY (round_id, trick, position),
    CONSTRAINT mistake_card_round_fk FOREIGN KEY (round_id) REFERENCES mistake_round (id) ON DELETE CASCADE
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4;
