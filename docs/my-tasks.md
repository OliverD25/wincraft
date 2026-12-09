# Tasks on you: WinCraft

Updated: 2026-11-29. Kept by the my-tasks skill. `/my-tasks` shows this
list; say "done 1" to close task 1. Secret values never go here, only names.

Next number: 70
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Open

### 69. Try the ClaudeDeck card when a chat needs you

- **State:** Ready to test. 0.20.148 is released (checked 2026-12-02).
- **Kind:** test · **Added:** 2026-12-02 (PC)
- **Why:** you asked that a click on a Claude notification opens the
  chat's own window. The Claude app's notification cannot do that, so
  ClaudeDeck now shows its own card (design section 20, approved
  2026-12-02). Built in 0.20.148.
- **Agent can check:** nothing; only you can see the card and click it.

**Steps**

1. Update WinCraft: press `Alt+Space`, type "update", pick
   **Update WinCraft**, press `Enter`. The palette's bottom line should
   say v0.20.149 (it has the card and the sign-in fix).
2. Wait until a chat asks you something or needs your approval, while
   that chat's window is NOT in front. A card shows at the bottom right,
   above the taskbar: "WinCraft · ClaudeDeck", then
   "{chat name} asks you" (or "needs your approval"), the question, and
   the amber **Open** button.
3. Click **Open** (or anywhere on the card). That chat comes to the
   front: its own window if it has one. The card closes.
4. Next time, click the × instead. The card closes; the chat keeps its
   mark in ClaudeDeck.
5. When two chats wait, the card shows the newest one and, at the bottom
   left, "1 more chat needs you". A click on those words opens ClaudeDeck
   with the other chat picked.
6. Press `Alt+Space`, type "needs you", pick
   **ClaudeDeck: Open the chat that needs you**. The waiting chat opens.
   With no chat waiting, a balloon says
   "ClaudeDeck: no chat needs you now."
7. Optional, to stop getting two notices for one question: in the Claude
   app, turn off its own notifications (Claude's settings, the
   Notifications part), or in Windows: Settings → System →
   Notifications → "Claude" → switch it off. Leave the main
   "Notifications" switch at the top on: when it is off, the WinCraft
   card stays quiet too.
8. Tell this chat "done 69", or what looked wrong.

**Done when:** a click on the card opens the chat that asks you.
