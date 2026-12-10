//! `/reset`: starting over, in a group or in your own DM.
//!
//! Nothing is deleted on the first `/reset`: it says what would go and
//! records the request. Only `/reset confirm`, from the same person in the
//! same chat within `CONFIRM_WITHIN`, deletes anything; `/reset cancel`
//! drops the request. A `/reset confirm` with no request in front of it
//! does nothing, so a copy-pasted one can't wipe a chat by itself.
//!
//! - In a group (anyone in it can ask; the confirmation is the safeguard):
//!   the group's todo and shopping lists, and every point earned in it, so
//!   its leaderboard starts from 0. Its settings stay, and so do members'
//!   own prayer logs, levels and DMs.
//! - In a DM: that person's DM lists, all their points (in every chat,
//!   groups too), levels, personal bests, Jot history, and their prayer
//!   log except the last couple of days (see `repo::reset::reset_user`).
//!   Their settings stay, Jot's and push's included. Group lists are the
//!   family's, so they're never touched.

use chrono::{DateTime, Duration, NaiveDate, Utc};
use sqlx::SqliteConnection;

use crate::bot::emoji::{CLEARED as RESET, PROBLEM};
use crate::bot::{Context, my_settings};
use crate::error::AppError;
use crate::parser::ResetCommand;
use crate::points::STAR;
use crate::repo::reset::{self as stored, Counts};
use crate::settings::Settings;

/// How long after `/reset` a `/reset confirm` still counts. Short, so a
/// request forgotten about can't be confirmed by accident hours later.
pub const CONFIRM_WITHIN: Duration = Duration::minutes(5);

/// The prayer log from this many days before today stays: the missed-
/// prayer sweep looks at today and yesterday on the clock of each place
/// it checks, which can be a day behind the person's own.
const KEEP_PRAYER_DAYS: i64 = 2;

const WARNING: &str = "⚠️";
const CANCELLED: &str = "👍";

pub async fn command(
    conn: &mut SqliteConnection,
    ctx: &Context,
    defaults: &Settings,
    command: ResetCommand,
) -> Result<String, AppError> {
    let text = match command {
        ResetCommand::Ask => {
            let counts = counts(conn, ctx, defaults).await?;
            stored::request(conn, ctx.chat_id, ctx.sender.id, ctx.now).await?;
            ask_text(ctx.is_group, &counts)
        }
        ResetCommand::Confirm => match stored::take(conn, ctx.chat_id, ctx.sender.id).await? {
            None => format!("{PROBLEM} There's no reset waiting. Send `/reset` first."),
            Some(at) if !is_fresh(at, ctx.now) => format!(
                "{PROBLEM} That reset was asked for more than {} minutes ago, so I've \
                     dropped it and nothing was deleted. Send `/reset` again to start over.",
                CONFIRM_WITHIN.num_minutes()
            ),
            Some(_) => {
                let counts = counts(conn, ctx, defaults).await?;
                if ctx.is_group {
                    stored::reset_group(conn, ctx.chat_id).await?;
                } else {
                    let keep_from = keep_prayers_from(conn, ctx, defaults).await?;
                    stored::reset_user(conn, ctx.sender.id, ctx.chat_id, keep_from, ctx.now)
                        .await?;
                }
                done_text(ctx.is_group, &counts)
            }
        },
        ResetCommand::Cancel => match stored::take(conn, ctx.chat_id, ctx.sender.id).await? {
            Some(_) => format!("{CANCELLED} Reset cancelled. Nothing was deleted."),
            None => format!("{PROBLEM} There's no reset waiting to cancel."),
        },
    };
    Ok(text)
}

/// Whether a request made at `requested_at` can still be confirmed.
pub fn is_fresh(requested_at: DateTime<Utc>, now: DateTime<Utc>) -> bool {
    now - requested_at <= CONFIRM_WITHIN
}

async fn counts(
    conn: &mut SqliteConnection,
    ctx: &Context,
    defaults: &Settings,
) -> Result<Counts, AppError> {
    Ok(if ctx.is_group {
        stored::group_counts(conn, ctx.chat_id).await?
    } else {
        let keep_from = keep_prayers_from(conn, ctx, defaults).await?;
        stored::user_counts(conn, ctx.sender.id, ctx.chat_id, keep_from).await?
    })
}

/// The first prayer date a DM reset keeps, on the person's own clock.
async fn keep_prayers_from(
    conn: &mut SqliteConnection,
    ctx: &Context,
    defaults: &Settings,
) -> Result<NaiveDate, AppError> {
    let today = my_settings(conn, ctx, defaults).await?.today(ctx.now);
    Ok(today - Duration::days(KEEP_PRAYER_DAYS))
}

/// "1 todo", "3 todos".
fn count(n: i64, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

/// What `/reset` says it would delete, and how to go ahead.
pub fn ask_text(is_group: bool, counts: &Counts) -> String {
    let lines = if is_group {
        format!(
            "{WARNING} *Reset this group?*\n\
             This deletes, for everyone here:\n\
             • the todo list ({todos}, done or not)\n\
             • the shopping list ({shopping})\n\
             • every point earned in this group ({points} {STAR}), so the leaderboard starts again from 0\n\
             \n\
             The group's settings, prayer reminders and reports stay, and so does \
             everything in your own chats with me.",
            todos = count(counts.todos, "todo", "todos"),
            shopping = count(counts.shopping, "item", "items"),
            points = counts.points,
        )
    } else {
        format!(
            "{WARNING} *Reset your data?*\n\
             This deletes:\n\
             • your todo list here ({todos}, done or not) and shopping list here ({shopping})\n\
             • all your points ({points} {STAR}), from every chat, groups too, with your levels and personal bests\n\
             • your prayer history ({prayers}), apart from the last couple of days\n\
             • your Jot entries ({jot})\n\
             \n\
             Your settings stay (Jot and push too), and so do group lists.",
            todos = count(counts.todos, "todo", "todos"),
            shopping = count(counts.shopping, "item", "items"),
            points = counts.points,
            prayers = count(counts.prayers, "prayer", "prayers"),
            jot = count(counts.jot_entries, "entry", "entries"),
        )
    };
    format!(
        "{lines}\n\n*There's no undo.* To go ahead, send `/reset confirm` within {} minutes. \
         `/reset cancel` stops it.",
        CONFIRM_WITHIN.num_minutes()
    )
}

/// The reply once a reset has run.
pub fn done_text(is_group: bool, counts: &Counts) -> String {
    if is_group {
        format!(
            "{RESET} Done: this group is reset. Deleted {todos}, {shopping} and {points} {STAR}. \
             The leaderboard starts again from 0.",
            todos = count(counts.todos, "todo", "todos"),
            shopping = count(counts.shopping, "shopping item", "shopping items"),
            points = counts.points,
        )
    } else {
        format!(
            "{RESET} Done: your data is reset. Deleted {todos}, {shopping}, {points} {STAR}, \
             {prayers} and {jot}. Your settings are as they were.",
            todos = count(counts.todos, "todo", "todos"),
            shopping = count(counts.shopping, "shopping item", "shopping items"),
            points = counts.points,
            prayers = count(counts.prayers, "logged prayer", "logged prayers"),
            jot = count(counts.jot_entries, "Jot entry", "Jot entries"),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Apis;
    use crate::bot::run_command;
    use crate::bot::tests::times;
    use crate::db::test_pool;
    use crate::parser::BotCommand;
    use crate::repo::users::User;
    use crate::testkit::{Family, seed_family, utc};

    const NOW: &str = "2026-10-27T12:00:00Z";
    const AT: &str = "2026-10-20T09:00:00Z";

    fn ctx(chat_id: i64, is_group: bool, sender: &User, now: &str) -> Context {
        Context {
            chat_id,
            is_group,
            sender: sender.clone(),
            now: utc(now),
        }
    }

    async fn run(conn: &mut SqliteConnection, ctx: &Context, command: ResetCommand) -> String {
        run_command(conn, ctx, &Apis::new(times()), BotCommand::Reset(command))
            .await
            .unwrap()
            .into_text()
    }

    /// How many rows `table` has for chat `chat_id`.
    async fn in_chat(conn: &mut SqliteConnection, table: &str, chat_id: i64) -> i64 {
        let sql = match table {
            "todos" => "SELECT COUNT(*) FROM todos WHERE chat_id = ?",
            "shopping_items" => "SELECT COUNT(*) FROM shopping_items WHERE chat_id = ?",
            "points" => "SELECT COUNT(*) FROM points WHERE chat_id = ?",
            "chat_settings" => "SELECT COUNT(*) FROM chat_settings WHERE chat_id = ?",
            "chat_members" => "SELECT COUNT(*) FROM chat_members WHERE chat_id = ?",
            other => panic!("no query for {other}"),
        };
        sqlx::query_scalar(sql)
            .bind(chat_id)
            .fetch_one(conn)
            .await
            .unwrap()
    }

    /// How many rows `table` has for person `user_id`.
    async fn of_user(conn: &mut SqliteConnection, table: &str, user_id: i64) -> i64 {
        let sql = match table {
            "points" => "SELECT COUNT(*) FROM points WHERE user_id = ?",
            "levels_reached" => "SELECT COUNT(*) FROM levels_reached WHERE user_id = ?",
            "prayer_log" => "SELECT COUNT(*) FROM prayer_log WHERE user_id = ?",
            "jot_entries" => "SELECT COUNT(*) FROM jot_entries WHERE user_id = ?",
            other => panic!("no query for {other}"),
        };
        sqlx::query_scalar(sql)
            .bind(user_id)
            .fetch_one(conn)
            .await
            .unwrap()
    }

    async fn all(conn: &mut SqliteConnection, table: &str) -> i64 {
        let sql = match table {
            "todos" => "SELECT COUNT(*) FROM todos",
            "points" => "SELECT COUNT(*) FROM points",
            other => panic!("no query for {other}"),
        };
        sqlx::query_scalar(sql).fetch_one(conn).await.unwrap()
    }

    async fn todo(conn: &mut SqliteConnection, chat_id: i64, title: &str, by: i64) {
        sqlx::query(
            "INSERT INTO todos (chat_id, title, created_by, created_at) VALUES (?, ?, ?, ?)",
        )
        .bind(chat_id)
        .bind(title)
        .bind(by)
        .bind(AT)
        .execute(conn)
        .await
        .unwrap();
    }

    async fn item(conn: &mut SqliteConnection, chat_id: i64, name: &str, by: i64) {
        sqlx::query(
            "INSERT INTO shopping_items (chat_id, name, added_by, created_at) VALUES (?, ?, ?, ?)",
        )
        .bind(chat_id)
        .bind(name)
        .bind(by)
        .bind(AT)
        .execute(conn)
        .await
        .unwrap();
    }

    /// A todo point: `todo_id` must differ each time (one award per todo).
    async fn point(conn: &mut SqliteConnection, user: i64, chat_id: i64, todo_id: i64, n: i64) {
        sqlx::query(
            "INSERT INTO points (user_id, chat_id, source, source_id, reason, points, day, at)
             VALUES (?, ?, 'todo', ?, 'done', ?, '2026-10-20', ?)",
        )
        .bind(user)
        .bind(chat_id)
        .bind(todo_id)
        .bind(n)
        .bind(AT)
        .execute(conn)
        .await
        .unwrap();
    }

    async fn prayed(conn: &mut SqliteConnection, user: i64, day: &str) {
        sqlx::query(
            "INSERT INTO prayer_log (user_id, prayer_date, prayer, status, prayed_at)
             VALUES (?, ?, 'asr', 'prayed', ?)",
        )
        .bind(user)
        .bind(day)
        .bind(AT)
        .execute(conn)
        .await
        .unwrap();
    }

    /// Lists, points, prayers and Jot for Bilal and Khadija, in the group
    /// and in Bilal's DM.
    async fn seed(conn: &mut SqliteConnection, f: &Family) {
        let (b, k, group, dm) = (f.bilal.id, f.khadija.id, f.group, f.dm);
        todo(conn, group, "fix the tap", b).await;
        todo(conn, group, "call school", k).await;
        todo(conn, dm, "gym", b).await;
        item(conn, group, "milk", b).await;
        item(conn, dm, "socks", b).await;
        item(conn, dm, "pens", b).await;
        point(conn, b, group, 101, 3).await;
        point(conn, k, group, 102, 2).await;
        point(conn, b, dm, 103, 1).await;
        for user in [b, k] {
            sqlx::query(
                "INSERT INTO levels_reached (user_id, category, level, reached_at)
                 VALUES (?, 'todos', 2, ?)",
            )
            .bind(user)
            .bind(AT)
            .execute(&mut *conn)
            .await
            .unwrap();
        }
        // Long ago and today: only the old one goes in a DM reset.
        prayed(conn, b, "2026-10-10").await;
        prayed(conn, b, "2026-10-27").await;
        prayed(conn, k, "2026-10-10").await;
        sqlx::query(
            "INSERT INTO jot_settings (user_id, interval_minutes, start_local, end_local, updated_at)
             VALUES (?, 120, '09:00', '18:00', '2026-10-01T00:00:00Z')",
        )
        .bind(b)
        .execute(&mut *conn)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO jot_entries (user_id, logged_at, day, text)
             VALUES (?, ?, '2026-10-20', 'wrote the report')",
        )
        .bind(b)
        .bind(AT)
        .execute(&mut *conn)
        .await
        .unwrap();
        for chat in [group, dm] {
            sqlx::query(
                "INSERT INTO chat_settings (chat_id, city, country) VALUES (?, 'Leicester', 'GB')",
            )
            .bind(chat)
            .execute(&mut *conn)
            .await
            .unwrap();
        }
    }

    #[test]
    fn a_request_lasts_five_minutes() {
        let at = utc(NOW);
        assert!(is_fresh(at, at));
        assert!(is_fresh(at, utc("2026-10-27T12:05:00Z")));
        assert!(!is_fresh(at, utc("2026-10-27T12:05:01Z")));
    }

    #[test]
    fn asking_says_what_goes_and_how_to_confirm() {
        let counts = Counts {
            todos: 1,
            shopping: 2,
            points: 40,
            prayers: 12,
            jot_entries: 1,
        };
        let group = ask_text(true, &counts);
        assert!(group.contains("1 todo,"), "{group}");
        assert!(group.contains("(2 items)"), "{group}");
        assert!(group.contains(&format!("40 {STAR}")), "{group}");
        assert!(
            group.contains("`/reset confirm` within 5 minutes"),
            "{group}"
        );
        let dm = ask_text(false, &counts);
        assert!(dm.contains("12 prayers"), "{dm}");
        assert!(dm.contains("1 entry"), "{dm}");
        assert!(dm.contains("groups too"), "{dm}");
        assert!(dm.contains("`/reset cancel`"), "{dm}");
    }

    #[tokio::test]
    async fn confirming_without_asking_deletes_nothing() {
        let pool = test_pool().await;
        let mut conn = pool.acquire().await.unwrap();
        let f = seed_family(&mut conn, utc(NOW)).await;
        seed(&mut conn, &f).await;

        let reply = run(
            &mut conn,
            &ctx(f.group, true, &f.bilal, NOW),
            ResetCommand::Confirm,
        )
        .await;
        assert!(reply.contains("no reset waiting"), "{reply}");
        assert_eq!(all(&mut conn, "todos").await, 3);
        assert_eq!(all(&mut conn, "points").await, 3);
    }

    #[tokio::test]
    async fn group_reset_clears_its_lists_and_points_only() {
        let pool = test_pool().await;
        let mut conn = pool.acquire().await.unwrap();
        let f = seed_family(&mut conn, utc(NOW)).await;
        seed(&mut conn, &f).await;
        let bilal = ctx(f.group, true, &f.bilal, NOW);

        let ask = run(&mut conn, &bilal, ResetCommand::Ask).await;
        assert!(ask.contains("2 todos"), "{ask}");
        assert!(ask.contains("(1 item)"), "{ask}");
        assert!(ask.contains(&format!("5 {STAR}")), "{ask}");
        // Asking alone deletes nothing.
        assert_eq!(all(&mut conn, "todos").await, 3);

        // Someone else can't confirm Bilal's request.
        let khadija = ctx(f.group, true, &f.khadija, "2026-10-27T12:01:00Z");
        let reply = run(&mut conn, &khadija, ResetCommand::Confirm).await;
        assert!(reply.contains("no reset waiting"), "{reply}");
        assert_eq!(all(&mut conn, "todos").await, 3);

        let bilal = ctx(f.group, true, &f.bilal, "2026-10-27T12:02:00Z");
        let done = run(&mut conn, &bilal, ResetCommand::Confirm).await;
        assert!(done.contains("this group is reset"), "{done}");

        assert_eq!(in_chat(&mut conn, "todos", f.group).await, 0);
        assert_eq!(in_chat(&mut conn, "shopping_items", f.group).await, 0);
        assert_eq!(in_chat(&mut conn, "points", f.group).await, 0);
        assert_eq!(in_chat(&mut conn, "chat_settings", f.group).await, 1);
        assert_eq!(in_chat(&mut conn, "chat_members", f.group).await, 2);
        // The DM, prayer logs and levels are untouched.
        assert_eq!(in_chat(&mut conn, "todos", f.dm).await, 1);
        assert_eq!(in_chat(&mut conn, "points", f.dm).await, 1);
        assert_eq!(of_user(&mut conn, "prayer_log", f.bilal.id).await, 2);
        assert_eq!(of_user(&mut conn, "levels_reached", f.bilal.id).await, 1);

        // The request was used up.
        let again = run(&mut conn, &bilal, ResetCommand::Confirm).await;
        assert!(again.contains("no reset waiting"), "{again}");
    }

    #[tokio::test]
    async fn dm_reset_clears_the_senders_own_data_and_keeps_settings() {
        let pool = test_pool().await;
        let mut conn = pool.acquire().await.unwrap();
        let f = seed_family(&mut conn, utc(NOW)).await;
        seed(&mut conn, &f).await;
        let bilal = ctx(f.dm, false, &f.bilal, NOW);
        let (b, k) = (f.bilal.id, f.khadija.id);

        let ask = run(&mut conn, &bilal, ResetCommand::Ask).await;
        assert!(ask.contains("1 todo,"), "{ask}");
        assert!(ask.contains("(2 items)"), "{ask}");
        assert!(ask.contains(&format!("4 {STAR}")), "{ask}");
        assert!(ask.contains("(1 prayer)"), "{ask}");
        let done = run(&mut conn, &bilal, ResetCommand::Confirm).await;
        assert!(done.contains("your data is reset"), "{done}");

        assert_eq!(in_chat(&mut conn, "todos", f.dm).await, 0);
        assert_eq!(in_chat(&mut conn, "shopping_items", f.dm).await, 0);
        // His points go from every chat, the group's too; Khadija's stay.
        assert_eq!(of_user(&mut conn, "points", b).await, 0);
        assert_eq!(of_user(&mut conn, "points", k).await, 1);
        assert_eq!(of_user(&mut conn, "levels_reached", b).await, 0);
        assert_eq!(of_user(&mut conn, "levels_reached", k).await, 1);
        assert_eq!(of_user(&mut conn, "jot_entries", b).await, 0);
        // Today's prayer stays, so it isn't marked missed; the old one goes.
        let kept: Vec<String> =
            sqlx::query_scalar("SELECT prayer_date FROM prayer_log WHERE user_id = ?")
                .bind(b)
                .fetch_all(&mut *conn)
                .await
                .unwrap();
        assert_eq!(kept, ["2026-10-27"]);
        assert_eq!(of_user(&mut conn, "prayer_log", k).await, 1);
        // Group lists are the family's; settings stay; Jot starts afresh.
        assert_eq!(in_chat(&mut conn, "todos", f.group).await, 2);
        assert_eq!(in_chat(&mut conn, "chat_settings", f.dm).await, 1);
        let jot_from: DateTime<Utc> =
            sqlx::query_scalar("SELECT updated_at FROM jot_settings WHERE user_id = ?")
                .bind(b)
                .fetch_one(&mut *conn)
                .await
                .unwrap();
        assert_eq!(jot_from, utc(NOW));
    }

    #[tokio::test]
    async fn a_late_confirmation_deletes_nothing() {
        let pool = test_pool().await;
        let mut conn = pool.acquire().await.unwrap();
        let f = seed_family(&mut conn, utc(NOW)).await;
        seed(&mut conn, &f).await;

        run(
            &mut conn,
            &ctx(f.dm, false, &f.bilal, NOW),
            ResetCommand::Ask,
        )
        .await;
        let late = ctx(f.dm, false, &f.bilal, "2026-10-27T12:06:00Z");
        let reply = run(&mut conn, &late, ResetCommand::Confirm).await;
        assert!(reply.contains("nothing was deleted"), "{reply}");
        assert_eq!(all(&mut conn, "points").await, 3);
        // And it's dropped, not left to confirm later.
        let reply = run(&mut conn, &late, ResetCommand::Confirm).await;
        assert!(reply.contains("no reset waiting"), "{reply}");
    }

    #[tokio::test]
    async fn cancelling_drops_the_request() {
        let pool = test_pool().await;
        let mut conn = pool.acquire().await.unwrap();
        let f = seed_family(&mut conn, utc(NOW)).await;
        seed(&mut conn, &f).await;
        let bilal = ctx(f.group, true, &f.bilal, NOW);

        let none = run(&mut conn, &bilal, ResetCommand::Cancel).await;
        assert!(none.contains("no reset waiting to cancel"), "{none}");
        run(&mut conn, &bilal, ResetCommand::Ask).await;
        let cancelled = run(&mut conn, &bilal, ResetCommand::Cancel).await;
        assert!(cancelled.contains("Nothing was deleted"), "{cancelled}");
        let reply = run(&mut conn, &bilal, ResetCommand::Confirm).await;
        assert!(reply.contains("no reset waiting"), "{reply}");
        assert_eq!(all(&mut conn, "todos").await, 3);
    }
}
