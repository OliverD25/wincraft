# Stage D12: Claude Projects in the list

Planned 2026-12-23 on the creator's word, after a Q&A. A Claude Project is a
workspace in the Claude app: one main chat (the coordinator) and threads, the
separate jobs it starts.

## The creator's decisions (2026-12-23)

- **Look:** a project is a row in the chat list, its threads stand under it.
- **Icon:** a project has an icon of its own before its name, so it is seen at
  once that the row is a project and not a session (the creator's wish of the
  same day). Its shape alone must tell it, without the colour.
- **Threads:** those that work, wait for the user or changed in the last day.
  The others are behind one line, "N older".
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

## Step 2: the design

The session "WinCraft-Fleet (fork) - Tasks&Design" draws the rows, in dark and
light, for a window of about 1463 x 1598 px, after the test.

## Step 3: the build

- An adapter of its own; the engine learns "a chat with children", not
  "Claude Project" (principle 5, Every agent is equal).
- Fleet only shows and opens. It never answers in a thread (principle 1).
- Test files with made-up projects, a broken copy and an old one.
- `docs/ui-map.md`, the notes of the release and a task for the creator.
