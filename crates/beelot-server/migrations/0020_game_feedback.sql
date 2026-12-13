-- The answers to "was this game fun?" (US-245), counted by day, game and language. A row holds no player, session, address
-- or table: nothing links an answer to anyone.
CREATE TABLE game_feedback (
    day      DATE        NOT NULL,
    variant  VARCHAR(16) NOT NULL,
    language VARCHAR(8)  NOT NULL,
    answer   VARCHAR(3)  NOT NULL,
    total    INT UNSIGNED NOT NULL,
    PRIMARY KEY (day, variant, language, answer)
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4;
