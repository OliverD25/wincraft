# Stage D10: work through your tasks in Fleet (plan of 2026-12-22)

Goal: the creator does the tasks of a project step by step inside Fleet, and
always knows the step they are on. The picture is
[design.png](../../design/fleet/task-walk/design.png) (made by `make.py` next to
it). A design is a picture to follow, not code to port.

Today they open `docs/my-tasks.md` in VS Code, show its preview, and lose
their place between the steps.

## What the creator decided (Q&A of 2026-12-22)

- **Look:** all steps show, the current one is framed, done ones shrink.
- **Place:** a second page, **Tasks**, in the right part, next to **Stats**.
  It shows the tasks of the picked chat's project, and the chat list stays in
  view at the left: this is the main way (said again on 2026-12-22). The page
  stays on **Tasks** while other chats are picked, and each task keeps its
  place. A click on a task on the **Tasks** tab opens it there too. In a narrow window the task
  covers the list, with a way back.
- **Ticks:** in the task file (only the box of that step) and in Fleet's own
  memory, in case an agent overwrites the file.
- **A step that looks wrong:** a note, then go on, or send the report now.
- **The end:** Fleet copies a report ("107 done", with the notes) and opens the
  project's chat. The creator pastes it. An agent checks and closes the task.
- **The update icon:** reads the files at once, and shows when the list changed
  and when an agent checked it last. **Check with the agent** copies
  `/my-tasks` and opens the project's chat.
- **Extras:** copy buttons for commands and texts, links that open, and a
  **Continue** line.
- Not in the first version: the small step window in mini mode, and a hotkey
  for "step done".

## Defaults the agent chose

- Plain numbered steps (`1. ...`, the old layout) can be ticked too, but only
  in Fleet's memory: such a file has no boxes, and Fleet adds none.
- Fleet changes a file only when the step's line is still there word for word.
  Else it keeps the tick in its memory and says so. It writes the whole file
  in one move, keeps its line ends, and never commits.
- The copy it changes is the copy it shows (the highest `Next number:`).
- A tick in Fleet's memory belongs to the step's words, not to its number, so
  it stays right when an agent renumbers the steps.
- A decision shows its options as a choice. The report is then "3: keep".
- "Checked by an agent" is the newest `Checked <date>` in the open tasks, else
  the file's `Updated:` date.
- After a report the task shows **Reported 21:52** until an agent closes it.
- Keys: `Space` ticks, `W` looks wrong, `C` copies, `N` and `P` next and previous
  task, `F5` reads again, `Esc` goes back.

## Steps

1. **Read a task's steps** (`src/plugins/fleet/tasks/steps.rs`, pure): parts,
   boxes, numbers and ranges ("1-4."), "You see" and "Expect" lines, code,
   links, options, the fold, both layouts.
2. **Remember and write** (`tasks/progress.rs`, `tasks/tick.rs`): the memory
   and the careful change of one box.
3. **The Tasks page** (`src/plugins/fleet/page/walk/`): the list, the task,
   the note, the end, the keys.
4. **The update icon and the ages**, on Stats and on Tasks.
5. **Commands for agents**: `tasks show` and `tasks tick` with `--dry-run`.
6. **Docs, texts and pictures**: ui-map, README ("never written" is no longer
   true), CODE-CHANGES, marketing, a test task for the creator.

Steps 1 and 2 come first; 3 needs both; 4 and 5 can go beside it.

## Rules that decide here

- Never surprise the user (Fleet's constitution, 1): a file changes only by
  the creator's click or key, and only one box of it.
- Your data stays on your PC (2): the report goes to the clipboard, nowhere
  else.
- Fast (3): files are read in the background, and only while the window shows.
- Keyboard first (7), plain English and no text under 12 px (9).

## Done when

The points stand in the [roadmap](../roadmap.md), stage D10.
