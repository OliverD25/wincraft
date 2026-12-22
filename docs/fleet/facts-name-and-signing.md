# Facts: the name Fleet, and signing the exe

Looked up on 2026-12-22 with a web search. Trademark registers were not searched.

## Who else is called Fleet

| Name | What it is | How close |
|---|---|---|
| [Fleet (fleetdm.com)](https://fleetdm.com/articles/coding-agents-models-and-ai-policy) | a company with software that manages a firm's computers; it also shows how many Claude Code and Codex sessions a firm runs | same name, near topic, other buyers |
| [Fleet Command: Agents](https://apps.apple.com/us/app/fleet-command-agents/id6784483356) | an iPhone app that shows live coding sessions and can approve commands | near name, same idea, other device |
| [Fleetify](https://dev.to/fleetify/i-built-a-desktop-app-to-run-every-ai-coding-tool-in-one-place-2ggp) | a free desktop app that runs several coding agents side by side | near name, near idea, same device |
| [FleetCode](https://github.com/built-by-as/FleetCode) | a GitHub project that runs several agent sessions | near name, near idea |
| [JetBrains Fleet](https://blog.jetbrains.com/fleet/2025/12/the-future-of-fleet/) | a code editor, ended on 2025-12-22 | same name, gone |

So the name is hard to find in a search, and people may mix the products up. In
texts it helps to write "Fleet by intellekt". A legal answer (may the name be
used for this kind of software) needs a search in the trademark registers or a
lawyer.

## Signing the exe for free

Decided 2026-12-22: apply again after Fleet's public launch, not before
2027-02-15. WinCraft applied in October 2026 and was refused because the project
was too new (README, "Code Signing Policy"). SignPath asks for a project that
people know; it names no number of stars or downloads.

Without a signature Windows SmartScreen warns, and Defender judges an unknown
exe more strictly. [SignPath Foundation](https://signpath.org/terms) signs open
source projects for free. Its conditions, in short:

- an open source licence, no closed parts, maintained, documented, and
  **already released** in the form that gets signed;
- the exe is built automatically from the public source;
- Windows shows **SignPath Foundation** as the publisher, not the author;
- two-factor sign-in for GitHub and SignPath;
- a "Code signing policy" on the project's page, with their sentence and the
  roles (author, reviewer, approver); a person approves each release;
- they can stop it or withdraw the certificate when a rule is broken.

It needs an account and an agreement in the owner's name, so only the owner can
apply. The first pre-release goes out unsigned.

## Defender blocks the public Fleet 0.6.1 (checked 2026-12-22, 22:40)

- 21:19 the public file (sha256 017582b4) scanned clean, with signatures
  1.467.123.0. 22:29 signatures 1.467.125.0 came. 22:36 Defender removed the
  running, installed Fleet as `Trojan:Win32/Bearfoos.B!ml`.
- It blocks the file itself: a second, separate download of the same file cannot
  be opened any more (error 225), and a scan reports it. So other PCs with these
  signatures can block it too. Not checked on another PC.
- Fleet 0.6.0 and WinCraft 0.32.1 scan clean with the same signatures.
- The Codex hook line is not shown to be the cause: the local build of 0.6.0 was
  hit at 20:38 in a test with no Codex.
- The line cannot lose its ` | Write-Output`: PowerShell does not wait for an exe
  without a console window, and Codex would get no answer. A second, smaller exe
  for the hook would be one more unknown, unsigned file.
- `!ml` names a verdict by machine learning. What helps: a report to Microsoft as
  a false alarm, and a signature.
