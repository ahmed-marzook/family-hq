//! `/reset`: the pending requests, what a reset would delete, and the
//! deleting itself (see `crate::reset` for what each kind keeps, and why).

use chrono::{DateTime, NaiveDate, Utc};
use sqlx::SqliteConnection;

/// Records (or restarts) `user_id`'s request to reset `chat_id`.
pub async fn request(
    conn: &mut SqliteConnection,
    chat_id: i64,
    user_id: i64,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO reset_requests (chat_id, user_id, requested_at) VALUES (?, ?, ?)
         ON CONFLICT (chat_id, user_id) DO UPDATE SET requested_at = excluded.requested_at",
        chat_id,
        user_id,
        now
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes `user_id`'s request in `chat_id`, and returns when it was made
/// (`None`: there wasn't one). Taken, not just read, so a request is used
/// at most once, whether it turns out to be fresh or stale.
pub async fn take(
    conn: &mut SqliteConnection,
    chat_id: i64,
    user_id: i64,
) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    sqlx::query_scalar!(
        r#"DELETE FROM reset_requests WHERE chat_id = ? AND user_id = ?
           RETURNING requested_at AS "requested_at: DateTime<Utc>""#,
        chat_id,
        user_id
    )
    .fetch_optional(conn)
    .await
}

/// How much a reset would delete: shown before it runs, and said after.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    pub todos: i64,
    pub shopping: i64,
    /// The sum of the points rows that would go (so it can be negative).
    pub points: i64,
    /// Prayer log rows (a DM reset only).
    pub prayers: i64,
    /// Jot entries (a DM reset only).
    pub jot_entries: i64,
}

/// What resetting the group `chat_id` would delete.
pub async fn group_counts(
    conn: &mut SqliteConnection,
    chat_id: i64,
) -> Result<Counts, sqlx::Error> {
    let row = sqlx::query!(
        r#"SELECT
             (SELECT COUNT(*) FROM todos WHERE chat_id = ?1) AS "todos!: i64",
             (SELECT COUNT(*) FROM shopping_items WHERE chat_id = ?1) AS "shopping!: i64",
             (SELECT COALESCE(SUM(points), 0) FROM points WHERE chat_id = ?1) AS "points!: i64""#,
        chat_id
    )
    .fetch_one(conn)
    .await?;
    Ok(Counts {
        todos: row.todos,
        shopping: row.shopping,
        points: row.points,
        ..Counts::default()
    })
}

/// What resetting `user_id`, whose DM is `dm_chat_id`, would delete.
/// `keep_prayers_from`: see `reset_user`.
pub async fn user_counts(
    conn: &mut SqliteConnection,
    user_id: i64,
    dm_chat_id: i64,
    keep_prayers_from: NaiveDate,
) -> Result<Counts, sqlx::Error> {
    let row = sqlx::query!(
        r#"SELECT
             (SELECT COUNT(*) FROM todos WHERE chat_id = ?2) AS "todos!: i64",
             (SELECT COUNT(*) FROM shopping_items WHERE chat_id = ?2) AS "shopping!: i64",
             (SELECT COALESCE(SUM(points), 0) FROM points WHERE user_id = ?1) AS "points!: i64",
             (SELECT COUNT(*) FROM prayer_log
              WHERE user_id = ?1 AND prayer_date < ?3) AS "prayers!: i64",
             (SELECT COUNT(*) FROM jot_entries WHERE user_id = ?1) AS "jot_entries!: i64""#,
        user_id,
        dm_chat_id,
        keep_prayers_from
    )
    .fetch_one(conn)
    .await?;
    Ok(Counts {
        todos: row.todos,
        shopping: row.shopping,
        points: row.points,
        prayers: row.prayers,
        jot_entries: row.jot_entries,
    })
}

/// Deletes the group's lists, the numbers its list messages used, and
/// every point earned in it. Settings, prayer reminders, report settings
/// and the bookkeeping of what's been sent stay; so do members' own prayer
/// logs, levels and DMs. Run it in a transaction.
pub async fn reset_group(conn: &mut SqliteConnection, chat_id: i64) -> Result<(), sqlx::Error> {
    reset_lists(conn, chat_id).await?;
    sqlx::query!("DELETE FROM points WHERE chat_id = ?", chat_id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// Deletes the person's DM lists, all their points (from every chat),
/// levels, personal bests, Jot history and their prayer log before
/// `keep_prayers_from`. Settings stay: the DM's, Jot's and push. Run it in
/// a transaction.
///
/// The prayer log from `keep_prayers_from` on stays because the missed-
/// prayer sweep (`prayer::tracking`) still looks at today and yesterday:
/// it marks an ended prayer with no log row as missed, so wiping a prayer
/// already ticked off today would turn it into a ❌.
pub async fn reset_user(
    conn: &mut SqliteConnection,
    user_id: i64,
    dm_chat_id: i64,
    keep_prayers_from: NaiveDate,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    reset_lists(conn, dm_chat_id).await?;
    sqlx::query!("DELETE FROM points WHERE user_id = ?", user_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query!("DELETE FROM levels_reached WHERE user_id = ?", user_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query!("DELETE FROM bests_announced WHERE user_id = ?", user_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query!(
        "DELETE FROM prayer_log WHERE user_id = ? AND prayer_date < ?",
        user_id,
        keep_prayers_from
    )
    .execute(&mut *conn)
    .await?;
    sqlx::query!("DELETE FROM jot_entries WHERE user_id = ?", user_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query!("DELETE FROM jot_prompts WHERE user_id = ?", user_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query!("DELETE FROM jot_summaries WHERE user_id = ?", user_id)
        .execute(&mut *conn)
        .await?;
    // `jot_prompts` and `jot_summaries` are also the claims that keep each
    // prompt and summary to one send. With them gone, moving Jot's start
    // to now keeps today's already-sent ones from going out again (Jot
    // never sends a slot from before `updated_at`).
    sqlx::query!(
        "UPDATE jot_settings SET updated_at = ? WHERE user_id = ?",
        now,
        user_id
    )
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// A chat's todo and shopping lists, and the numbers its list messages used.
async fn reset_lists(conn: &mut SqliteConnection, chat_id: i64) -> Result<(), sqlx::Error> {
    sqlx::query!("DELETE FROM todos WHERE chat_id = ?", chat_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query!("DELETE FROM shopping_items WHERE chat_id = ?", chat_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query!("DELETE FROM wa_message_context WHERE chat_id = ?", chat_id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}
