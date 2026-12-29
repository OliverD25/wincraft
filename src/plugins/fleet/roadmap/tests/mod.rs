//! The tests of the page Roadmap. All names and texts here are invented; a
//! real project's files are only counted, by hand (`real`).

mod cli;
mod keys;
mod now;
mod page;
mod plans;
mod queue;
mod reader;
mod real;
mod shots;
mod stages;

/// A roadmap with one track, as most are: finished stages at the end, the
/// newest first, points with a check mark and their proof.
const PLAIN: &str = "# Roadmap: Bike rental

Project: Bike rental
Current stage: 3: Booking by phone
Board: https://claude.ai/artifact/Abc123 (whiteboard)
Updated: 2026-12-17 (stage 5 was added)

Stages are rough drafts.

<!-- The template:
## Stage 9: Not a stage
Status: current
-->

## Goal plans

1. \u{23f8} **G1 'One shop'** \u{b7} paused \u{b7} 1 of 5 tasks done \u{b7} [plan](goal-plans/g1.md)
2. \u{1f7e1} **G2 'First bookings'** \u{b7} made 2026-12-01 \u{b7} 3 of 7 tasks done \u{b7} Goal: ten people book a bike \u{b7} [plan](goal-plans/2026-12-01-g2.md)

## Stage 3: Booking by phone

Status: current
Size: M
Goal: A person books a bike with a phone,
without a call.
Scope:
- A page with the free bikes
- A form (Q1)
Done when:
- \u{2705} The page shows the free bikes (met 2026-12-10: PR 7, `test_free`)
- The form takes a name and a day
  and says when a day is full
  - a part of the point above
- One real booking arrives (owner task 12)
Links: none

## Stage 4: Repairs

Status: planned 2026-12-15 (the owner's words)
Goal: A broken bike is out of the list.
Done when:
- A broken bike is not offered

## Stage 5: Second city

Status: draft
Goal: The same in another city.

## Later, not planned

- Electric bikes (when somebody asks)

## Finished stages

## Stage 2: Prices

Status: done, 2026-12-05
Done when:
- [x] Every bike has a price
- [X] **A week** costs [less](x.md)
Delivered: prices for all bikes.

## Stage 1: List of bikes
Status: done 2026-11-20
Delivered: the list.
";

/// Tracks, a stage with none, and finished stages of both.
const TRACKS: &str = "# Roadmap: Bakery

Current stages: T2 (oven), M1 (shop); T1 is done
Board: none
Updated: 2026-12-20

# Track 1: The oven (main)

## Stage T2: Bread at night

**Status:** current and planned
**Goal:** Bread is ready at six.

Done when:

- [x] The oven starts by itself
- [ ] Nobody is in the bakery at night

## Stage T3: Cakes

Status: built; a taste test is open: two people
Done when: a cake is sold

# Track 2: The shop

## Stage M1: Opening hours

Status: current
Done when:
1. [x] The door says the hours
2. [ ] The site says them too

## Stage M2: Holidays
Status: draft

## Finished stages

## Stage T1: Clean kitchen
Status: done, 2026-11-01

## Stage T0: The plan
Status: done, 2026-10-01

## Stage M0: A name
Status: dropped, 2026-10-20
";

/// Ids alone, with the status in the heading and check boxes as points.
const BARE: &str = "# Roadmap \u{2014} kite

## K0 Setup \u{2014} done 2026-12-10
- [x] A folder
- [x] Done when: the wind is known (12 lines)

## K1 \u{2014} Paper (done 2026-12-11)

Done when:
- [x] The paper is cut.
  (2026-12-11: by hand)

## K2 \u{2014} First flight (current)
- [ ] It flies
- [x] It lands

## K3 \u{2014} A longer tail (two metres first; more after a test)

## Q1 what about rain

No answer yet.
";
