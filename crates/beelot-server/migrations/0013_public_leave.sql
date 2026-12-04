-- Leaving a public match (US-231): a signed-in player whose seat a bot took over during a public match between humans,
-- once per account and match. A repeated leaver waits before joining another public table.
CREATE TABLE public_leave (
    account_id UUID        NOT NULL,
    match_id   UUID        NOT NULL,
    left_at    DATETIME(6) NOT NULL,
    PRIMARY KEY (account_id, match_id),
    INDEX public_leave_recent_idx (account_id, left_at),
    CONSTRAINT public_leave_account_fk FOREIGN KEY (account_id) REFERENCES account (id) ON DELETE CASCADE
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4;
