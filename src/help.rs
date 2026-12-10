//! The `/help` pages: an overview, and one page per topic with examples.
//!
//! Plain text only, so it's easy to keep up to date: when a command
//! changes, change its page here. Pure functions, no database.

/// The topics `/help <topic>` knows, and the words that lead to each.
const TOPICS: [(&str, &[&str]); 9] = [
    ("shop", &["shop", "shopping", "buy", "got", "list"]),
    ("todo", &["todo", "todos", "task", "tasks"]),
    (
        "prayers",
        &["prayers", "prayer", "prayed", "salah", "salat", "namaz"],
    ),
    (
        "settings",
        &["settings", "setting", "city", "timezone", "location"],
    ),
    ("weather", &["weather", "forecast", "rain"]),
    ("moon", &["moon", "hijri", "islamic", "month", "crescent"]),
    ("push", &["push", "notifications", "notification", "ntfy"]),
    (
        "points",
        &["points", "point", "pts", "score", "leaderboard", "history"],
    ),
    ("jot", &["jot", "j", "journal", "log", "diary"]),
];

const OVERVIEW: &str = "🤖 *Family HQ help*
I keep shared lists for each group I'm in, and private ones when you message me directly. Commands start with + (add) or / (show or change).

🛒 *Shopping*: `+shop milk, eggs` · `/shop` · `+got milk`
📝 *Todos*: `+todo fix the tap -d fri -p high` · `/todo` · `+done 2` or `+done gym` · `+skip 2`
⭐ *Points*: `/points`, earned by finishing todos and praying
🕌 *Prayers*: `/prayers` · `/prayers on` · `+prayed asr` · `/prayers week`
⚙️ *Settings*: `/settings` · `/settings city Leicester, GB` · or share your location with me
🌤️ *Weather*: `/weather` · `/weather hourly` · `/weather tomorrow` · `/weather week`
🌙 *Moon*: `/moon`
🔔 *Push*: `/push on` in your chat with me, for prayer reminders in the ntfy app
✏️ *Jot*: `/jot on` in a DM with me, and I'll ask what you've done · `+jot wrote the report` · share your day in a group with `/jot today` or `/jot week`

Short forms: `+s` shop · `+g` got · `+t` todo · `+d` done · `+p` prayed · `+j` jot · `/s` · `/t` · `/p` · `/w` · `/m` · `/h` · `/j`

For the full page on a topic, with examples:
`/help shop` · `/help todo` · `/help points` · `/help prayers` · `/help settings` · `/help weather` · `/help moon` · `/help push` · `/help jot`

I react 👍 to every command I understand. No reaction means I didn't recognise it.

⚠️ *Start over*: `/reset` in a group clears its lists and points; with me directly, it clears your own lists, points, prayer history and Jot. Settings stay. I'll show what goes and wait for `/reset confirm` first.

🧹 If you stop using me for a while, your private lists and settings may be cleared: I'll message you a few days before, and anything you send keeps them. A group nobody uses me in gets a warning too, then I leave it.";

const SHOP: &str = "🛒 *Help: shopping list*
Each group has its own list; in a DM with me it's your private list.

*Add items*
`+shop milk` · `+shop milk, eggs, bread` (commas or new lines between items)
`+buy` works too. Items already on the list are skipped.
\"and\" doesn't split items: `+shop mac and cheese` is one item.

*See the list*
`/shop`: numbered list of what's left to buy, plus how many are bought.

*Tick items off*
• Reply (swipe) to a `/shop` list with the numbers: `1 3`
• Or without replying: `+got milk, eggs` (by name) or `+got 1 3` (numbers from the latest `/shop` list here). `+bought` works too.
• Reply `remove 2` to a list to delete an item instead.
In a group, I @mention whoever bought it (\"✅ @Bilal bought *eggs*\"), so everyone knows it's done.

*Tidy up*
`/shop clear`: empties the whole list.
`/shop clear bought`: removes only the ticked-off items.";

const TODO: &str = "📝 *Help: todos*
Each group has its own todos; in a DM with me they're your private ones.

*Add*
`+todo fix the tap`: assigned to you.
`+todo fix the tap, call the school, bins`: several at once (commas or new lines).
`+todo @Khadija book dentist`: assigned to someone in this group. Names are what I show in `/settings everyone`; people appear once they've sent a message here.

*Due date and priority*
Add them at the end: `+todo renew passport -d fri -p high`.
`-d` (or `--due`, `--by`): `today`, `tmr`, a day like `fri` (the next one, or today if it's Friday), `15-03`, or `15-03-2027`.
`-p` (or `--priority`): `high`, `medium` or `low` (or `h`, `m`, `l`).
With several todos, they're for all of them: `+todo hoover, bins -d sat`.
To change them later, reply to a `/todo` list: `due 2 fri`, `due 2 none`, `priority 2 high`, `priority 2 none`.

*See them*
`/todo`: a progress bar (and how much of your day is left), then everyone's todos under their name: ⬜ still to do, ✅ done (with when, and who if someone else did it).
Open todos come in date order: ⚠️ overdue first, then 📅 the soonest due, then ones with no date. On the same day, 🔴 high comes before 🟠 medium and 🟢 low.
`/todo all`: the same todos as one list, in order, with who each is for.
`/todo overdue`, `/todo due`, `/todo high`: just the open todos that are late, have a due date, or are high priority.
`/todo Khadija` (or `/todo @Khadija`): just one person's, with their own progress. `/todo mine` for yours.
Every view uses the same numbers, so `+done 5` is the same todo whichever you looked at.

*Reminders*
`/todo reminders on`: if you have open todos here, I'll remind you at 08:00, 13:00, 18:00 and 22:00 on your own clock. Off unless you turn it on, and each person chooses for themselves. `/todo reminders off` stops them.

*Finish one*
• Reply to a `/todo` list: `done 2`, or `1 3` for several.
• Or any time, without replying: `+done 2` (`+d 2`) using the numbers from the latest `/todo`, or `+done gym` using part of the title.
The reply shows the updated progress bar.

*Skip one*
For a todo that won't be done: reply `skip 2` to a `/todo` list, or send `+skip 2` or `+skip gym`. It stays on the list as ⏭️ skipped (with who and when), so there's a record, and it doesn't count against the progress bar.

*Delete*
Reply `remove 2` to a `/todo` list.
`/todo clear done`: removes the ✅ done and ⏭️ skipped todos.
`/todo clear`: empties the whole list. Each todo still open counts as skipped (−1 ⭐ for whoever it was for).

The numbers always mean the list you replied to, even if it's old.";

const POINTS: &str = "⭐ *Help: points*
Finishing a todo earns points for whoever ticks it off:
• 🔴 high priority: 3 · medium or none: 2 · 🟢 low: 1
• Done on or before its due date: +1
• Done after its due date: 1 less (but always at least 1)
• Skipped: −1. Removing a todo neither earns nor costs anything.
• Still open when the list is cleared with `/todo clear`: −1, like a skip, for whoever it was for.
• Overdue: −1 a day for whoever it's for, from the day after it was due, for up to 7 days. The 8am todo reminder says what it cost.
The reply to `done 2` shows what it earned, like \"✅ Done: *fix the tap* · +4 ⭐\".

*Prayers*
Each prayer you tick off earns points too, in the chat you ticked it in (a push button counts in your chat with me):
• Prayed on time: 2 · made up: 1 · missed: 0
Untick it and its points go; `+prayed asr on time` or `late` changes them.

*Jot*
With Jot on (`/help jot`), answering a prompt earns 1, for up to 3 prompts a day, and a day with every prompt answered earns 2 more (skipped ones don't count either way). Extra `+jot` lines earn nothing. Jot counts towards 📝 Todos.

*Levels*
Everything you earn is also XP, which never resets: 🕌 Prayers and 📝 Todos each have their own level, and your Overall level is the two added up. A skip doesn't cost XP. Each new level is announced once, in the reply that earned it.

*See them*
`/points` in a group: this week's leaderboard (Monday to Sunday) 🥇🥈🥉 with each person's Overall level, and who has earned what today. Only points earned in that group count; everyone starts from 0 each Monday.
`/points` with me directly: your levels, then your own points from every chat: today, this week, last week, and each of the last 7 days. With Jot on, how many prompts you answered this week and your run of full days (never what you wrote).

*Your history* (only with me directly, it's private)
`/points weeks`: your last 12 weeks as bars, this week against your average, and your best week ever.
`/points months`: the same for your last 12 months, each next to the same month a year before.
`/points year` (or `/points 2025`): the year's total, its best week, month and day, and the levels you gained.
Beat your best week or month and I'll say so (🌟), once.

*Sunday summary*
In a group, every Sunday at 8pm: the week's leaderboard, how each person did against last week, a champion for 🕌 prayers, 📝 todos and overall, and the best day. Only in weeks when someone earned points.
`/points reports here` (the default), `/points reports dm` (each person gets just their own week, privately) or `/points reports off`.

*Monthly review*
With me directly, on the 1st of each month at 8pm: last month against the one before and a year before, the levels you gained, your best week and day, and your prayer record. On 1 January, your year in review too. Only for a month you earned something in.
`/points reports off` (with me directly) stops them; `/points reports on` brings them back.

Clearing done todos doesn't take anyone's points away.";

const PRAYERS: &str = "🕌 *Help: prayers*
*Today's times*
`/prayers`: today's Islamic date and moon phase, then each prayer's start and end time: ✅ prayed, 🕐 made up, ❌ missed.

*Reminders*
`/prayers on`: in this chat, a reminder when each prayer starts, and another shortly before it ends (20 min by default). `/prayers off` stops them.
In a group, everyone is @mentioned on *their own* times: someone abroad gets their own reminder at their local time. Set yours by messaging me privately (`/settings city …`, or just share your location). People who haven't use the group's settings.
The \"ending soon\" reminder only goes to people who haven't prayed yet.

*Mark a prayer as prayed*
• React to its reminder with any emoji (remove the reaction to undo). I'll reply to confirm, with how many you've prayed that day.
• Or type `+prayed asr`. Several: `+prayed fajr, dhuhr`. All five: `+prayed all`. Spellings like zuhr, asar, esha work too.
• Or by number, 1 (Fajr) to 5 (Isha), as shown in `/prayers`: `+p 3` is Asr, `+p 1 3` is Fajr and Asr.

*Missed and made up*
With reminders on, a prayer whose time ends without a tick is marked ❌ missed. Ticking it off after that marks it 🕐 made up.
Forgot to tick it in time? `+prayed asr on time` puts it right. `+prayed asr late` marks one as made up. Add `yesterday` for yesterday's: `+prayed yesterday isha on time`.

*Your progress*
`/prayers week` / `/prayers month`: how many you've prayed, your longest streak (on-time prayers in a row), which you missed, and a heatmap: 🟩 all 5 · 🟨 3–4 · 🟧 1–2 · 🟥 none · ⬜ no record.

*Reports*
With reminders on, I send a 🎉 when all 5 are prayed in a day, and the same summary every Sunday and at each month's end.
`/prayers reports here` (the default), `dm` (in a group: each person gets their own, privately) or `off`.

*When prayers end*
Fajr ends at sunrise, Dhuhr at Asr, Asr at Maghrib, Maghrib at Isha, and Isha at Islamic midnight.

City, calculation method, Asr school and reminder timing: see `/help settings`.";

const SETTINGS: &str = "⚙️ *Help: settings*
Settings belong to a chat: in a DM with me they're *your own*; in a group they're shared by the group. Anything you don't set uses the defaults.

`/settings`: show this chat's settings.
`/settings everyone`: in a group, each member's own settings.

*Location and time*
📎 *Share your location* with me (in a private chat): I'll use the nearest town and its timezone. The easiest way.
`/settings city Leicester, GB`: sets the city and its timezone to match. Leave out the country to keep the current one.
`/settings timezone Europe/London`: only if the city's timezone is wrong for you.

*Prayers*
`/settings method 3`: calculation method. `/settings methods` lists them (3 = Muslim World League).
`/settings school hanafi` or `/settings school shafi`: how Asr is calculated.
`/settings ending 20`: how many minutes before a prayer ends the last reminder comes.

`/settings reset`: back to the defaults (reminders stay on or off).";

const WEATHER: &str = "🌤️ *Help: weather*
`/weather`: the weather now and the rest of today, how far through the season and the year we are, and sunrise, sunset and daylight.
`/weather hourly`: the next 12 hours, with the chance of rain.
`/weather tomorrow` (or `tmr`): tomorrow's forecast.
`/weather week`: the next seven days.

It's for *your* town: the one in your own settings (message me `/settings city …` or share your location privately), or this group's if you haven't set one. Seasons are your town's: the other way round south of the equator. In the tropics they're its usual wet and dry seasons (hot and cooler in a desert), from the last 10 years of weather there.";

const MOON: &str = "🌙 *Help: moon*
`/moon` (or `/m`): the moon's phase and how much of it is lit, today's Islamic date, moonrise and moonset in your town, and when the next new and full moons are.

`/prayers` shows the Islamic date and phase too.

The Islamic date comes from AlAdhan's calculated calendar, so it can be a day off from the moon sighting your mosque follows. A new Islamic month starts once the new crescent is seen, usually a day or two after the new moon.";

const JOT: &str = "✏️ *Help: jot*
An opt-in log of what you've done, so you can see where your time went. Set up and used in a DM with me.

`/jot on`: every 2 hours between 09:00 and 18:00, on your own clock, I'll ask what you've done since the last prompt.
`/jot on 90m 08:30-17:00`: your own interval (`1h`, `90m`, `2h`, `3h`: anything from 30m to 4h) and active hours.
`/jot on 2h 09:00-18:00 -days mon-fri`: only on some days (`mon-fri`, `mon,wed,fri`, `weekdays`, `weekends`; the default is every day).
`/jot`: is it on, the interval, the hours and the next prompt.
`/jot pause 3h` or `/jot pause today`: no prompts for a while; they start again by themselves.
`/jot off`: stops the prompts.
`/jot today`: today as a timeline, with `—` where nothing was logged and `+jot` lines marked (extra). Also `/jot yesterday`, or a day like `/jot mon`.
`/jot week`: one line per day of the last 7 (`Mon 4/5 · Tue 5/5`).
After the last prompt of the day I send today's timeline once, in this DM.
I skip a prompt if you logged something in the last 30 minutes, and a prompt that would land just after a prayer time waits until 15 minutes after it.

*Sharing*
Send `/jot today` or `/jot week` (also `/jot yesterday` or `/jot mon`) in a group to share your own day or week there, on your own clock. Only you can share yours: nobody can see anyone else's. Prompts, summaries and everything else stay in this DM.

*Jotting*
Reply to a prompt, or just send your answer within 30 minutes of one, and I save it for that slot. Commands still work as normal while a prompt is open.
Reply `skip` (or 😴) to a prompt you don't want to answer: it shows as skipped, not missed.
`+jot wrote the report` (or `+j ...`) saves a line any time; while a prompt is open it answers that prompt.

*Points*
Each prompt you answer earns 1 ⭐ (up to 3 a day), and a day with every prompt answered earns 2 more, with the day's summary. Skipped prompts count neither way; extra `+jot` lines earn nothing. `/points` shows your Jot week and your run of full days. What you write stays here: it's only shown in a group when you share it yourself, and never to anyone else otherwise.";

const PUSH: &str = "🔔 *Help: push notifications*
Get prayer reminders as phone notifications too, through the free *ntfy* app, with a Prayed button that ticks the prayer off without opening WhatsApp. WhatsApp reminders carry on as before.

`/push on`: turn it on. I'll send you step-by-step setup: the app to install (Android or iPhone), and the server and topic to subscribe to. Send it again any time to see them (say for a new phone).
`/push test`: send a test push, with a button to check it reaches me.
`/push`: is it on?
`/push off`: stop. `/push on` later gives you a new topic.

Push is personal, so these work in your own chat with me, not in a group. Keep your topic to yourself: anyone who has it can read your pushes.";

/// The topic a typed word leads to ("namaz" → "prayers"), if any.
pub fn topic(word: &str) -> Option<&'static str> {
    let word = word.trim().to_lowercase();
    // Find the topic whose list of words contains what was typed.
    TOPICS
        .iter()
        .find(|(_, words)| words.contains(&word.as_str()))
        .map(|(name, _)| *name)
}

/// The help text for `/help` (no topic) or `/help <topic>`.
pub fn page(topic: Option<&str>) -> String {
    let Some(topic) = topic else {
        return OVERVIEW.to_string();
    };
    match self::topic(topic) {
        Some("shop") => SHOP.to_string(),
        Some("todo") => TODO.to_string(),
        Some("prayers") => PRAYERS.to_string(),
        Some("settings") => SETTINGS.to_string(),
        Some("weather") => WEATHER.to_string(),
        Some("moon") => MOON.to_string(),
        Some("push") => PUSH.to_string(),
        Some("points") => POINTS.to_string(),
        Some("jot") => JOT.to_string(),
        _ => format!(
            "❓ There's no help page for \"{topic}\". Try `/help shop`, `/help todo`, \
             `/help prayers`, `/help settings`, `/help weather`, `/help moon`, `/help push`, \
             `/help points` or `/help jot`."
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overview_lists_every_topic() {
        let text = page(None);
        for (name, _) in TOPICS {
            assert!(
                text.contains(&format!("`/help {name}`")),
                "overview misses {name}"
            );
        }
    }

    #[test]
    fn each_topic_and_its_aliases_find_their_page() {
        assert!(page(Some("shop")).starts_with("🛒 *Help: shopping list*"));
        assert!(page(Some("Shopping")).starts_with("🛒 *Help: shopping list*"));
        assert!(page(Some("todos")).starts_with("📝 *Help: todos*"));
        assert!(page(Some("namaz")).starts_with("🕌 *Help: prayers*"));
        assert!(page(Some("timezone")).starts_with("⚙️ *Help: settings*"));
        assert!(page(Some("hijri")).starts_with("🌙 *Help: moon*"));
        assert!(page(Some("leaderboard")).starts_with("⭐ *Help: points*"));
    }

    #[test]
    fn unknown_topic_points_to_the_real_ones() {
        let text = page(Some("cooking"));
        assert!(text.contains("no help page for \"cooking\""), "{text}");
        assert!(text.contains("`/help shop`"));
    }

    #[test]
    fn pages_mention_the_commands_they_explain() {
        assert!(page(Some("shop")).contains("+got"));
        assert!(page(Some("todo")).contains("remove 2"));
        assert!(page(Some("todo")).contains("+skip gym"));
        assert!(page(Some("todo")).contains("-d fri -p high"));
        assert!(page(Some("todo")).contains("due 2 fri"));
        assert!(page(Some("todo")).contains("/todo overdue"));
        assert!(page(Some("points")).contains("/points reports dm"));
        assert!(page(Some("points")).contains("*Monthly review*"));
        for history in ["/points weeks", "/points months", "/points year"] {
            assert!(page(Some("points")).contains(history), "{history}");
        }
        assert!(page(Some("prayers")).contains("+prayed all"));
        assert!(page(Some("settings")).contains("/settings everyone"));
        assert!(page(Some("moon")).contains("`/moon` (or `/m`)"));
        for page in [page(None), page(Some("jot"))] {
            assert!(page.contains("`/jot today` or `/jot week`"), "{page}");
            assert!(page.contains("in a group"), "{page}");
        }
    }
}
