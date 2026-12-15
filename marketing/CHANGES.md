# Marketing changes

Format: - <date> | <feature key> | <what changed> | <commit> | open
When /marketing update handles a line, `open` becomes `done <date>`.

- 2026-11-16 | quickjump | pins of Claude chats reopen the chat by its link; pins follow title changes; R re-pins | 3f63e03 | open
- 2026-11-18 | claudedeck | right-click a chat: Give a Quick access number (QuickJump `` Win+` `` + digit opens it from anywhere); the number shows on the chat's row | f1a9bf3 | open
- 2026-11-18 | claudedeck | Ctrl+W hides ClaudeDeck to the tray (or minimises it with Live in the tray off), in mini mode too | 265705a | open
- 2026-11-18 | claudedeck | new Stats tab: tokens per chat, group, day, model and hour (Today or 7 days, weighed by model price, PC chats only); Token bar under each chat row | 3ce21b1 | open
- 2026-11-18 | claudedeck | the marked row follows QuickJump jumps at once, also to a chat opened in the Claude app's main window, and stays right while ClaudeDeck is hidden in the tray | dea634c | open
- 2026-11-18 | claudedeck | a View group in Settings and a View submenu in Quick settings: show or hide the status mark, the text line, time, project, jobs, model, Quick access numbers (new switch) and the token bar | 2977373 | open
- 2026-11-18 | claudedeck | Stats tab: Top chats bars cut by model, with each chat's tokens and share; the Token bar becomes Token mark (Line, Fill, Signal bars or Off) with Token mark counts (today or the last 7 days), Ctrl+B and Ctrl+Shift+B in the window, two palette commands | 006a0d2 | open
- 2026-11-18 | claudedeck | the token mark now has hotkeys that work from anywhere (Win+Alt+Shift+T turns it on or off; a second command switches today and 7 days, keys set in Settings); the Ctrl+B and Ctrl+Shift+B window keys are gone | 7d57be5 | open
- 2026-11-18 | quickjump | fixed numbers: a pin keeps its number until you move it, Alt+9 (and Put at number, ClaudeDeck's number menu) puts a window at 9 even with fewer pins, unpinning leaves the number empty and moves nothing else | f3a55d3 | open
- 2026-11-20 | claudedeck | a chat of a new project always shows: it goes to an unfolded New group, also after you renamed New to a group of your own | 37aeda9 | open
- 2026-11-22 | claudedeck | a chat in the cold line can be dragged into a group; it shows there for a day | 758ed98 | open
- 2026-11-23 | claudedeck | a note on a chat: right-click → Add a note… (or N) puts one line of your own text under the row; the × on hover or Remove the note takes it away; the hover panel shows all of it | be9abb9 | open
- 2026-11-24 | palette | a folder path typed or pasted with no prefix lists that folder, and Enter opens it in File Explorer; a path that is not there offers the nearest folder that exists | e2bfefd | open
- 2026-11-26 | claudedeck | groups stand apart: a bigger group name and a line above each group; the cold chats sit in their own darker area under a Cold chats header with their count and age ("3 chats · 1 – 3 days"), which folds with a click or the arrow keys, Space and Enter | c26f69b | open
- 2026-11-27 | claudedeck | pinning or unpinning the window no longer makes it blink | ea3e6ee | open
- 2026-11-28 | claudedeck | new setting Cold after (hours), 48 by default: a chat with no activity that long goes to Cold chats (Chats and Servers tabs), and the idle mark turns blue then; the Settings toggle is now Fold idle chats, the quick settings row says the time ("Fold chats idle for over 2 days") | 675a1de | open
- 2026-11-28 | claudedeck | Servers tab: a server chat stays listed until it turns cold (Cold after), then shows under Cold chats, instead of dropping off after 24 h | 26ffbd5 | open
- 2026-11-29 | claudedeck | search chats: Ctrl+F, a typed letter or the magnifier at the right of the tabs opens a box; the list shows only chats whose name, note, project or group holds the text, with the letters marked and "5 of 10"; Enter opens, Esc clears; the palette lists the same chats under ClaudeDeck chats | a07af1c | open
- 2026-12-02 | claudedeck | a card above the taskbar when a chat asks you or needs your approval; a click (or Open) opens that chat itself, not the main Claude window; "N more chats need you" opens ClaudeDeck; quiet when the chat is in front or Windows asks for quiet; setting Notify when a chat needs you, palette command ClaudeDeck: Open the chat that needs you | 2c6499e | open
- 2026-12-09 | core | start at sign-in heals itself: when WinCraft finds its start task never ran although you signed in after it was made (seen after a Defender restore), it makes the task again | e4d7766 | open
- 2026-12-14 | claudedeck | Always keep (K, or the chat's menu): a kept chat shows a small bookmark, never goes to Cold chats, keeps its note, group and pin for good, and stays listed after the Claude app archives it ("archived" tag) or deletes it ("not found"); server chats can be kept too, and the palette always finds kept chats | cfb709d | open
- 2026-12-14 | claudedeck | status marks that move: a chat that asks you or needs your approval breathes, Working turns, Background turns slowly; new setting Animate status marks (Follow Windows, Always, Never), and no extra work while no moving mark is in view | 13fd12e | open
- 2026-12-14 | claudedeck | when Only open windows is on and no chat window is open (for example after the Claude app restarted), the list shows all chats under a blue line "No chat windows are open. Showing all chats." instead of going empty, and goes back by itself when a window opens; mini mode shows the marks with a blue info icon | f5f627f | open
- 2026-12-14 | claudedeck | fix: a chat no longer shows Working after /compact or another app command; ClaudeDeck now reads past the lines such commands write | open
- 2026-12-14 | claudedeck | fix: in a narrow ClaudeDeck a chat's submenu (Quick access number, Move to group, Colour) no longer covers the menu; it opens under its row instead | open
- 2026-12-14 | claudedeck | fix: right after WinCraft starts, chats show their real status within seconds; ClaudeDeck reads only the end of each chat's history (about 600 MB at first instead of 3.4 GB on the creator's PC) | open
- 2026-12-14 | claudedeck | fix: the names no longer jump right and back for a moment when Win+Alt+X brings ClaudeDeck to the front; the row digits stay while the keyboard reaches the window | open
- 2026-12-14 | claudedeck | fix: a chat whose turn took under 3 seconds (a quick answer, /compact) no longer shows Working for ever, in ClaudeDeck and in WindowDeck | open
- 2026-12-14 | claudedeck | fix: a chat shows Working while /compact runs, not Idle, in ClaudeDeck and in WindowDeck | open
- 2026-12-14 | claudedeck | feat: a Waits for you tab, right after Chats, lists only the chats that need your OK, ask you or have a reply you have not opened (also from folded groups and servers), the longest wait first, with a count on the tab | open
- 2026-12-14 | claudedeck | fix: the Waits for you tab also lists waiting chats whose window you closed, even while Only open windows is on | open
- 2026-12-15 | claudedeck | perf: the moving status marks stand still after a minute with no key or mouse input, so ClaudeDeck uses no CPU while you are away | open
- 2026-12-15 | core | perf: while nobody uses the PC, WinCraft reads chats, servers and usage less often and wakes its threads only when there is work, so it uses less CPU in the tray | open
- 2026-12-15 | claudedeck | fix: a submenu that opens under its row starts folded the next time you open the menu | open
- 2026-12-15 | claudedeck | fix: a chat that wrote nothing for 30 minutes no longer shows Working, so a chat left open by a crash or a power cut shows Idle | open
- 2026-12-15 | claudedeck | feat: with Only open windows on, the list also shows kept chats and chats that ask you or need approval; a grey "no window" sign marks the ones without a window of their own | open
- 2026-12-15 | claudedeck | feat: a new line "Add a chat… (N not shown)" at the end of the list (Only open windows on): unfold it and click a chat to keep it in the list | open
- 2026-12-15 | claudedeck | feat: in the palette, Shift+Enter on a ClaudeDeck chat keeps it always listed, or stops keeping it | open
- 2026-12-15 | claudedeck | feat: a "Recently handled" part at the bottom of the Waits for you tab keeps the last 10 chats that stopped waiting, so one click brings you back to a chat you just answered; × or Delete takes one out | open
- 2026-12-15 | bitwarden | feat: a new Bitwarden plugin searches your vault in the palette behind `bw ` (or Win+Alt+V) through the official Bitwarden CLI; Enter copies the password, Shift+Enter the username, Ctrl+Enter the 2FA code, Tab opens the site; copied secrets stay out of clipboard history and are cleared after 30 seconds; the vault locks again when Windows locks or WinCraft quits | open
- 2026-12-15 | claudedeck | feat: answer a chat's question or approval from the card above the taskbar: options, check boxes, your own words, several questions in steps, Allow once / Deny with a second click for risky commands; it waits up to 2 minutes (Hold a question on the card), then goes to the app; Win+Alt+U gives the card the keyboard | open
- 2026-12-15 | claudedeck | feat: in Waits for you, a chat whose question waits on the card unfolds to the same answer controls | open
- 2026-12-15 | bitwarden | fix: the Bitwarden: Search hotkey is now Win+Alt+Q; PowerToys Advanced Paste holds Win+Alt+V | open
- 2026-12-15 | shortcut_detector | feat: the shortcut checker reads PowerToys' settings (read only), so a key PowerToys uses through its keyboard hook, such as Advanced Paste on Win+Alt+V, now shows as App · PowerToys Advanced Paste instead of Free | open
