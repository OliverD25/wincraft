# The Captain tab: an optional game layer for Fleet

Approved by the creator on 2027-01-02, after a Q&A of 8 questions.
Sketches: [captain-tab.html](captain-tab.html) (the tab and the strip) and
[captain-levels.html](captain-levels.html) (style A, the pixel captain, was
chosen). Names and numbers in them are made up.

The goal: you see your progress at a glance, and you want to do the next task.

## What the creator chose

1. Fleet counts its own points (XP). AutoQuest stays apart.
2. XP comes from your finished tasks, a finished goal, a finished stage, an
   answered question and an empty Inbox.
3. A task gives its minutes plus small bonuses.
4. Extras: a daily goal, today's three, weeks in a row, badges.
5. The character is a pixel captain who earns clothes and gear.
6. The small pane is a strip at the bottom of the chat list.
7. The next gear shows as a shadow with its level; later gear is a question
   mark.
8. It is off at first. One switch turns the tab and the strip on and off, and
   the points stay. You start at level 1, past tasks do not count. Nothing is
   ever taken away. No sounds.

## The points

| What | XP |
|---|---|
| A finished task | 1 for each minute of its estimate; 10 when it has no time |
| It waited over 3 days | +5 |
| Agents wait for it | +5 |
| A finished goal | 100, plus 10 for each of its tasks |
| A finished stage | 250 |
| An answered question | 1, at most 20 a day |
| The Inbox is empty | 5, once a day |
| All of today's three | 20 |

The first three rows are the creator's choice; the limit of 20 and the bonus of
20 are proposals (default, say if wrong). So is the level step: 100 XP for
level 2, then 25 XP more for each next level. With 60 XP a day that gives
level 10 after about a month.

## Rules

- A task pays once for its number and project, also when several worktrees hold
  the list. A dropped task pays nothing.
- The done file does not hold the minutes. Fleet notes them while the task is
  open, and pays when the task stands in the done file. What was finished while
  Fleet was closed is paid at the next start. What was done before the switch
  was turned on is not.
- Today's three: one quick, one important, one old task that is ready now. They
  stay the same for the day. A click opens the task.
- A good week has 3 days with the daily goal. A missed day or week shows no red
  and no blame. The daily goal is 60 XP at first and can be changed.
- The strip says what you earned for about 4 seconds. A new level stays until
  you click it. No window, card or balloon outside Fleet.
- Everything works from the keyboard, and an agent can read the state by command.
  No command adds points.
- Only Fleet's own files on this PC. No network. No work while the switch is
  off, and the limits in `tools/fleet-limits.json` still hold.
- The gear of later levels is not shown or described to the creator before it
  is earned, except its shadow. Public texts do not describe it either.

## Open for the build

- The place of the tab in a narrow window, and its `Alt` number.
- The strip in mini mode (proposal: not shown).
- The strip while its tasks list is empty (proposal: "No tasks wait for you").
