# Stage D13: More in one view

Planned 2026-12-24. The creator approved the drawings (sections 31 to 34 of
`design/claude-design/Fleet.dc.html`, script `make_fleet_ideas.py`) and the
stage on 2026-12-23. Each part is a release of its own: part 1 is more rows and
the Notion link, part 2 is the sub-sessions, part 3 is the page Roadmap.

Lines marked "(default)" were chosen while planning, not by the creator.

## Part 1: more rows, and the Notion link

**Goal in numbers:** 24 chats, 4 groups and 3 servers take about 1020 px at
100 %, and about 732 px with one line for each chat. Today they take 1186 px. A
test builds that list and checks both heights.

### 1a. The tabs in the title bar

- One bar holds the icon, the tabs, the counts and the window's buttons. The
  word "Fleet" goes; the icon's hover panel says it (default).
- The rest of the bar still moves the window, and a double click on it still
  maximizes.
- The counts stand after the tabs when there is room, else they are left out
  (default). "Waits for you" has its own number.
- **Too narrow:** the two rows of today stay. The choice depends only on the
  window's width and the text size. So the room is measured with two-digit
  numbers on every tab and with the short update arrow. A new question must
  never move the list down.
- The tabs keep the text size of the list. The bar gets higher with them; the
  buttons keep their size (default).
- Mini mode and the page "copy my settings" stay as they are.

### 1b. Lower lines in the list

- A group's name is 24 px high (30 today); the gaps are those of the drawing.
- **"Cold chats 2" and "Add a chat… 118" share one line**, left and right. Each
  is a button of its own. What the cold line says today (the ages) goes to its
  hover panel. While the cold chats are open, "Add a chat…" stands on its own
  line under them, as today (default).
- **The servers share one line:** "server 1 · 9 jobs   server 2 · 3". They go
  on in a second line when they do not fit. What a line says today is in the
  hover panel. A server that does not answer is grey and says "offline". A
  server with a chat that waits for you has the colour of today.
- A server's chat that waits for the user keeps its own row under the servers'
  line, with the server's name on it.
- `↓` and `↑` still reach each of them: cold, add, then every server. `Enter`
  does what it does today.

### 1c. The switch "One line for each chat"

- Off for a new user. Places: the gear, View, under "A line of text"; the
  settings page "Chats"; a hotkey field with no keys.
- Grey when "A line of text" is off.
- The name comes first and is cut last. Then its small signs, then the text. The
  branch and the model show only when there is room left (default). Jobs, ring
  and time stay at the right.
- The word "Idle" is left out. Other status words stay.
- Every row has the same height in every status. The rows of Claude Projects and
  of server chats follow the switch too.
- "Waits for you" keeps two lines, because the question is the point there
  (default).

### 1d. The Notion link

- The last line of "About" on the page Stats: "Notion", "Open the desk". The
  mouse on it shows the full address. It can be reached by keyboard.
- The address is `board` in the project's `.claude/notion-desk.json`. A chat in a
  worktree uses its own copy, else the main checkout's.
- Only an `https` address whose host is `notion.so` or `notion.com`, or ends in
  `.notion.so` or `.notion.com`. Real files hold `app.notion.com`. No user name
  and no port in the address. Anything else: no line.
- Fleet reads the file off the drawing thread and never contacts Notion.

## Part 2: sub-sessions that are not in Fleet

- A sub-session is a chat forked from another one or started by it. The engine
  knows both already (`claude/sessions/lineage.rs`, and the same for Codex).
- **Under the main chat:** "3 more, not in Fleet", folded at first, with "1 quiet
  for 6 days" at the right. Open, the rows are dashed and have "Add". A
  sub-session of a sub-session counts under the nearest chat that is in Fleet
  (default).
- They are in no count, on no card and make no sound until they are added.
  "Add" does what "Always keep" does. One that asks the user still comes in by
  itself, as today.
- **The page Sessions** at the right: not in Fleet, in Fleet, same project folder
  with no link, archived, "Not needed". Keys: `↑` `↓`, `A` adds, `Enter` opens,
  `N` marks "Not needed".
- **"Not needed" is only Fleet's own mark.** It closes, archives and deletes
  nothing. It is kept with Fleet's settings and can be taken back.
- **One line at the end of the list:** "2 forgotten sub-sessions", for those not
  in Fleet and quiet for 3 days or more. No line when there are none.

## Part 3: the page Roadmap

- Read only, drawn by Fleet, with no web view (principle 2 of Fleet's
  constitution). It works without the internet.
- **Sources** in the project's folder: `docs/roadmap.md`, `docs/goal-plans/`,
  `docs/agents-tasks-queue.md` with `docs/agents-tasks-log/`, `docs/my-tasks.md`.
  A missing file leaves out its part. No roadmap file: no tab.
- **Order on the page:** the version and the last change with "Open the board"
  and "Open the file"; the goal with its ring; one row of stage cards per track;
  the points of the picked stage; "Work now" in four columns.
- "Open the board" shows only when the `Board:` line holds an `https` link on
  `claude.ai`.
- Real files differ: "Current stage" and "Current stages", stages with and
  without tracks, ticks as `[x]` and as a check mark. **When a part cannot be
  read, the page says so and shows no guess.**
- A click or `Enter` on a stage shows its points. The number of a task of the
  user opens it on the page Tasks. A task of the agents opens its file.
- Reading happens off the drawing thread and only when a file changed. The page
  Tasks already watches files; the same way is used.
- `Ctrl+1` opens Stats and `Ctrl+2` Tasks today. Sessions gets `Ctrl+3`
  and Roadmap `Ctrl+4` (default).

## Time and memory

The file with Fleet's limits does not exist yet; it is part of the stage "Fast"
(D6). So each part is measured before and after on the same PC: painting the list
with 200 chats, painting the new page, and reading the files. A part that makes
the list slower by more than a tenth does not ship until that is fixed.

## Rules for the build

- The repo is public: only invented names in code, tests, docs and pictures.
- Every new label goes into `docs/ui-map.md` in the same commit.
- A change that differs from the drawing gets a row in
  `design/claude-design/CODE-CHANGES.md`.
