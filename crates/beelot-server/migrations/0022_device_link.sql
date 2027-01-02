-- A new device asks to join an account (ADR-013, US-314): a short code shown on the new device and approved on a
-- device signed in with its passkey. Only the SHA-256 of the code and of the new device's secret are kept; the row goes
-- when the device collects its token, and expires after five minutes whether or not it does.
CREATE TABLE device_link (
    code_hash   BINARY(32)  NOT NULL PRIMARY KEY,
    secret_hash BINARY(32)  NOT NULL,
    created_at  DATETIME(6) NOT NULL,
    expires_at  DATETIME(6) NOT NULL,
    account_id  UUID,
    INDEX device_link_secret_idx (secret_hash),
    CONSTRAINT device_link_account_fk FOREIGN KEY (account_id) REFERENCES account (id) ON DELETE CASCADE
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4;
