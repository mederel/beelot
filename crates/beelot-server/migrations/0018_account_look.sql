-- The look of an account (US-235): the avatar its seats wear and the faces of its cards, kept with the account so they follow
-- the player to another device. Both are short names the page knows; null is the default look (the initial, French suits).
ALTER TABLE account
    ADD COLUMN avatar     VARCHAR(16) NULL,
    ADD COLUMN card_faces VARCHAR(16) NULL;
