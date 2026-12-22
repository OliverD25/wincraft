# Stage D8: the two-part window (plan of 2026-12-22)

> **Done 2026-12-22** · 4 of 4 points met (my-tasks 114 and 116, the creator's word)

Goal: Fleet fills the screen: the list at the left, the picked session at the
right. The creator picked layout C, "work first". The picture is section 27 of
[Fleet.dc.html](../../design/claude-design/Fleet.dc.html): 27c the
layout, 27d the same in half a screen, 27e the header buttons, 27f the empty
states, 27g the behaviour. A design is a picture to follow, not code to port.

The maximize button is step 0 and ships first, on its own.

## What the creator decided

- Today's list is the left part. The right part shows one session. It has a row
  of page names with one page now: **Stats**. More pages come later.
- It follows the picked row, not the mouse.
- It shows when the window is wide, and a header button hides it.
- One click opens a chat, everywhere, and the page shows it too. `Ctrl`+click or
  the arrow keys show the page without opening. A setting "Open a chat with"
  offers **Double-click**. (Changed by the creator on 2026-12-22 after a day of
  use. Before, a click showed the chat in the wide window only, and a
  double-click opened it: nobody could know how many clicks a place needed.)
- The page holds: now and context, tokens with an estimated cost, activity, the
  session's own plan, and the creator's open tasks of its project with links.
- Each of the creator's tasks shows its estimated time. The heading shows the
  number of tasks and their total time (asked for on 2026-12-22).

## Defaults the agents chose

- Two parts from 800 px width on. The list is 360 px wide, with a line to drag.
- The slim column of numbers is 320 px. It goes under the rest when the right
  part is narrower than 720 px.
- `Ctrl+E` shows and hides the right part. `F6` goes to the other part, `Esc`
  comes back to the list.
- In a narrow window the button makes the window 800 px wide. Hiding gives the
  old width back.
- No right part in mini mode.
- Money is always "about", with the words "Cost at API prices, an estimate.".
  The **Stats** tab at the left keeps showing no money (decided 2026-11-18).

## Steps

1. **The engine reads one session** (`crates/deck-engine` only): the shape is
   `src/agent/session.rs`; the Claude Code adapter fills it.
2. **The window in two parts** (`src/plugins/fleet` only): the parts, the
   line between, the header button, the keys, click and double-click.
3. **The Stats page**: the question or the state, the session's plan, your tasks,
   and the slim column.
4. **Tests and docs**: ui-map, a picture scene, a test task for the creator.

Steps 1 and 2-3 are built side by side; they share only `agent/session.rs`.

## Rules that decide here

- The page never waits for a file (Fleet's constitution, 3). Status, context,
  and tokens of today and 7 days show at once. The rest comes in after, with
  "counting…" meanwhile. Chat files reach 340 MB: only what was added is read.
- Every agent is equal (5): the window never names Claude Code. An agent that
  gives no numbers shows "Not known for this chat."
- Keyboard first (7), no text under 12 px (9).

## Done when

- Fleet maximizes and comes back to its old size and place
- the arrow keys and a click change the session at the right, and Enter opens it
- a chat file of 300 MB does not slow the list or the page down
- the creator has used the Stats page and says it is right
