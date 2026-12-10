-- `/reset` asks before it deletes anything: the first `/reset` only
-- records the request here, and `/reset confirm` from the same person in
-- the same chat, within a few minutes, runs it. Without a row here a
-- `/reset confirm` does nothing, so one typed (or pasted) on its own can't
-- delete anything.
--
-- At most one request per person per chat: asking again restarts the
-- clock. Both foreign keys cascade, so clearing a person or a chat
-- (`repo::cleanup`) takes their requests with them.
CREATE TABLE reset_requests (
    chat_id      INTEGER NOT NULL REFERENCES chats(id) ON DELETE CASCADE,
    user_id      INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    requested_at TEXT NOT NULL,
    PRIMARY KEY (chat_id, user_id)
) STRICT;
