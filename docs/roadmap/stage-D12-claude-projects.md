# Stage D12: Claude Projects in the list

Planned 2026-12-23 on the creator's word, after a Q&A. A Claude Project is a
workspace in the Claude app: one main chat (the coordinator) and threads, the
separate jobs it starts.

## What is built now: a small beta (decided 2026-12-23, in the evening)

The creator tried projects for a day and does not use them fully yet: only one
family of projects stays there, and new sessions are not added. Claude Projects
are a beta themselves. So Fleet gets a small beta, and the rest of this plan
waits. **Where this section and the older text below differ, this one counts.**

- **A switch** in Fleet's settings: "Claude Projects (beta)". It is off for
  everyone who did not turn it on (principle 1). Off means that Fleet does not
  read the copy at all.
- **In the list:** one row per project, with the project icon and a "beta" mark.
  Under it stand only the threads that work or wait for the user.
- **On the row:** how old the copy is, in quiet words ("as of 8 minutes ago").
  An old copy is normal for a quiet project and is never shown as a fault.
- **A click or `Enter`** opens the project or the thread in the Claude app.
- **The look** is approved (2026-12-23, section 30 of
  `design/claude-design/Fleet.dc.html`): a group "Claude Projects" at the end of
  the list. Waiting threads do not count in the header or on "Waits for you".
- **No pop-up cards and no sound for projects.** The state can be old, and the
  copy does not hold the question.
- **When the copy cannot be read** (another version, missing fields), the row
  says "Fleet cannot read Claude Projects now". All other chats work as before.
- **A thread that runs on this PC** is not shown twice, once Fleet can tell that
  both are the same.

Because nothing pops up, a late state does little harm. So the test with the
project windows closed is not needed for the beta and was stopped.

**Later, only when the creator says that projects became useful:**

- pop-up cards for waiting threads, and the richer question blocks;
- threads of the last day, "N older", and the switch for the threads per project;
- the closed-window test, which must come before any pop-up card.

What to do first on that day: run the test of step 1 again on the new version
of the app (its version number `v`, the fields, the link, the hooks, the official
docs), compare it with the results below, and propose the next version. Nothing
checks for this by itself; the creator says when.

## The creator's first decisions (2026-12-23, earlier the same day)

- **Look:** a project is a row in the chat list, its threads stand under it.
- **Icon:** a project has an icon of its own before its name, so it is seen at
  once that the row is a project and not a session (the creator's wish of the
  same day). Its shape alone must tell it, without the colour.
- **Threads:** those that work, wait for the user or changed in the last day.
  The others are behind one line, "N older".
- **A switch for the threads:** the project's card in the right part has a
  setting that shows or hides its threads in the list. It is kept for each
  project on its own. It is on at first, because the threads above were chosen
  (default, not the creator's word). With it off, the project's row still says
  when a thread waits for the user.
- **Question blocks:** Claude Projects ask their questions in a newer, richer
  block. Fleet's notification card must take it into account (the creator's wish
  of 2026-12-23, with a picture). See "Question blocks" below.
- **Source:** the Claude app's own undocumented copy is accepted. Fleet shows
  how old it is. When it breaks, Fleet says so and all other chats go on.
- **When:** now, before stage D6 'Fast'. First the test, then the design, then
  the build.

## Facts, measured on the creator's PC on 2026-12-23

- A project's threads ran in the cloud, also one that was given a folder of the
  PC: no transcript, no process and no session file appeared here. The app only
  notes the folder (`remote-session-spaces.json`).
- The official docs say that a thread can also run on the PC as a normal
  Claude Code session through Remote Control. Such a thread was not seen yet.
  Fleet would list it twice, once as a chat and once in the project, unless it
  joins them (the session file has a `bridgeSessionId`).
- No command, public interface or hook lists projects for a personal account
  (docs: https://code.claude.com/docs/en/claude-projects). `claude agents
  --json` lists only sessions on the PC.
- The Claude app keeps a copy in
  `%APPDATA%/Claude/IndexedDB/https_claude.ai_0.indexeddb.leveldb`. Seen in it:
  the project's id (`chan_...`) and name, each thread's id (`cmsg_...`), title
  and web link (`https://claude.ai/code/project/<chan>?thread=<cmsg>`),
  `thread_status` (`idle`, `working`, `needs_input`), a preview field, a flag
  for a waiting prompt, the bound sessions with `worker_status` and
  `status_bucket` (`review_ready`, `blocked`), and `readAt`, when the app read it.
- The copy got new entries within 45 s while the app was open. It is a browser
  database (LevelDB with V8 values). A repeat of a title or a state in it is an
  older copy; the newest one counts.

## Question blocks (seen on 2026-12-23)

What a question of a Claude Project shows, from the creator's picture:

- the thread's name on top, then the question as a bold title, then a text that
  can hold a link to a document, cut with "Show more";
- options with the letters A, B, C, each with a name and one line about it;
- a "Recommended" mark next to the name of one option;
- under each option, points for it (green plus) and against it (red minus);
- a last row, D: "Ask or answer in your own words", with a microphone, and "Skip".

What Fleet has today: a question, its short header, options with a name, a
description and an optional preview (`crates/deck-engine/src/card/form.rs`).
"(Recommended)" is only a part of the option's name.

What the test found: **the Claude app's copy does not hold the question.** For
the waiting thread the copy had only its state and a short line about what the
session needs (`post_turn_summary.needs_action`); the fields `cards` and
`open_decisions` were empty. No thread was kept in the copy as opened, so an
opened thread may hold more. The hook does not help for a thread in the cloud.

So there are two parts:

1. **Fleet's own cards** (Claude Code and Codex on this PC) can take over what
   fits: "Recommended" as a mark instead of a part of the name, and a place for
   points for and against. Those points show only when the agent sends them as
   data; Claude Code's question tool has no such field today. Fleet never makes
   them up from the description.
2. **A project's thread** gets a card that says which project and thread waits
   and what it needs, with one button that opens the thread. The answer is given
   in the Claude app, as step 3 says: Fleet never answers in a thread. If the
   whole question can be read later, the card shows it.

## Step 1: the test (before any design or build)

1. Does the copy refresh for a project that is not open in the app? How old
   does it get? This decides whether "asks you" in Fleet can be trusted.
2. Are all threads in it with title and state, or only those the app drew?
3. Can Fleet read it while the app runs, without a lock and without copying
   much? What does one read cost in time and memory (principle 3, Fast)?
4. Does it need a new dependency (a LevelDB reader)? If yes: the reason, and
   the creator's yes first (principle 8).
5. Which link opens a project and a thread in the desktop app? Session links
   have the form `claude://claude.ai/epitaxy/local_...`; for a project
   nothing is known. The web link is the fallback.
6. The copy also holds message texts. Read only names, titles, states, times
   and links; no texts in the log (principle 2, Your data stays on your PC).
7. Does the copy hold the icon and the colour the user chose for the project?
   If yes, Fleet can use that colour for its own project icon.

**Stop and report** when 1 fails: a "waiting" that comes an hour late is worse
than none. Then the creator decides again.

### Results so far (2026-12-23, read only)

1. **Fresh? Yes while something happens in an open project. Open for a closed
   project.** Watched on 2026-12-23 from 16:51 to 19:51, with the project open
   in windows of its own the whole time.
   - While the threads worked, the app wrote its entry about once a minute, so
     the state in it was up to about 1 minute old. There was one gap from
     16:36:04 to 16:40:18: a session that began to wait at 16:35:48 showed as
     waiting 4.5 minutes later. The cause is not known.
   - After 17:26 nothing happened in the project. The app then wrote only every
     8 to 26 minutes. Each of those entries showed the same states, so no change
     was seen late. How fast a change shows after such a quiet time was not seen.
   - So an old entry does not mean a wrong one. "As of 20 minutes ago" is normal
     for a quiet project, and Fleet must not show it as a fault.
   - With no project window open: **not measured.** The creator did not close the
     windows. `session-popouts.json` is a saved list, so a test must count the
     real windows too.
   - Neither session of the project is in the list of sessions that run on this
     PC. Fleet's own Claude Code hook therefore cannot fill the gap here.
2. **All threads? Probably.** The entry `project:<chan>` holds the full thread
   list with `thread_status`, `last_reply_at` and a `truncated` flag, and the
   sessions with title, `worker_status`, `status_bucket` and the thread they
   belong to. Seen with 3 threads; all were there. A project appears in
   the copy only after it was opened on this PC. No other local file that
   was searched holds a list of all projects with their states.
3. **Reading while the app runs: yes.** No lock stops it, and nothing is
   copied. The database is 1.4 MB. One read of all of it took 41 ms with a
   simple Python reader. Rust was not measured. Fleet can look at the file's
   time first and read only after a change.
4. **New dependency: none needed.** A reader of about 150 lines did the job: the
   log and table files, Snappy, and the part of the V8 format the entry uses.
   The app can replace a file between listing and opening it: read again then.
   Some fields are missing at times (`status_bucket` while a session runs).
5. **Link: works for the project.** `claude://code/project/<chan>?thread=<cmsg>`
   was opened once on 2026-12-23. In under 2 seconds the Claude app came to the
   front and showed the project. It used a window that was already open and
   replaced what that window showed. If the thread itself opened was not
   checked. Without `?thread=` the link opens the project (from the app's code).
   The app can switch the link off from its server, so the web link stays as the
   fallback.
6. **Private texts:** the same entry holds message texts (`body`) and session
   summaries. The reader must take only the named fields and drop the rest.
7. **Icon and colour: not found.** The project's entry has no such field, and
   neither do the open-windows file and the small key store.
8. **Names (looked up again before the build).**
   - The project's name stands only inside the title of its main session:
     `Project coordinator ("<name>")`. That session has the tag
     `hearth-overview`.
   - A thread row has no title. The name is, in this order: `title` of its bound
     session; `title` of a record in the main chat (`thread_started`,
     `device_folder_thread`) for the same thread; the words of a link to the
     thread that the main chat wrote (`[name](#cmsg_...)`); the first line of the
     message that started it (`body`), cut.
9. **What a waiting thread needs: not in the copy.** `post_turn_summary` belongs
   to the main session only. So the thread's row says "Needs your answer" and
   nothing more.
10. An entry of the kind `chat_project` is an ordinary project of the chat app,
    not one with threads. The beta leaves it out.

The entry has a version (`v` 3.2) and `readAt` times per part (chat, threads,
sessions). Fleet can show the oldest one as "as of".

## Step 2: the design

Only the small beta is drawn now: the row, its threads, the icon, the "beta"
mark, the "as of" words, the row that cannot be read, and the switch.

The session "WinCraft-Fleet (fork) - Tasks&Design" draws the rows, in dark and
light, for a window of about 1463 x 1598 px, after the test.

## Step 3: the build

- An adapter of its own; the engine learns "a chat with children", not
  "Claude Project" (principle 5, Every agent is equal).
- Fleet only shows and opens. It never answers in a thread (principle 1).
- Test files with made-up projects, a broken copy and an old one.
- `docs/ui-map.md`, the notes of the release and a task for the creator.

**Built on 2026-12-23** and released in Fleet 0.12.0: the engine's
`claude/app_projects` (the reader), `spaces.rs` (the neutral types), and Fleet's
`projects/` (the group, the rows, the page). To test the reader again on a new
version of the Claude app:
`APP_FOLDER=<%APPDATA%/Claude> cargo test --release -p deck-engine --test
projects_real -- --ignored --nocapture`. It prints counts, states and ages only.

