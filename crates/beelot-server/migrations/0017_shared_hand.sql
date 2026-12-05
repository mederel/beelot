-- Shared hands (US-234): a finished round's cards, opened by a link that holds a secret token. Only the token's hash is
-- kept, so reading the table gives no link. The record has no name, account or table.

CREATE TABLE shared_hand (
    token_hash CHAR(64)    NOT NULL PRIMARY KEY,
    record     LONGTEXT    NOT NULL,
    created_at DATETIME(6) NOT NULL,
    expires_at DATETIME(6) NOT NULL,
    INDEX shared_hand_expiry_idx (expires_at)
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4;
