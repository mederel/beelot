-- Clubs (US-232): a private club with an owner and members, who join with its code.

-- The club's join code is a random link, like a friend code; the owner shares it.
CREATE TABLE club (
    id            UUID        NOT NULL PRIMARY KEY,
    name          VARCHAR(30) NOT NULL,
    code          VARCHAR(32) NOT NULL,
    owner_account UUID        NOT NULL,
    created_at    DATETIME(6) NOT NULL,
    CONSTRAINT club_code_unique UNIQUE (code),
    CONSTRAINT club_owner_fk FOREIGN KEY (owner_account) REFERENCES account (id) ON DELETE CASCADE
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4;

-- The owner is a member too; the owner column of `club` says who may manage it.
CREATE TABLE club_member (
    club_id    UUID        NOT NULL,
    account_id UUID        NOT NULL,
    joined_at  DATETIME(6) NOT NULL,
    PRIMARY KEY (club_id, account_id),
    INDEX club_member_account_idx (account_id),
    CONSTRAINT club_member_club_fk FOREIGN KEY (club_id) REFERENCES club (id) ON DELETE CASCADE,
    CONSTRAINT club_member_account_fk FOREIGN KEY (account_id) REFERENCES account (id) ON DELETE CASCADE
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4;
