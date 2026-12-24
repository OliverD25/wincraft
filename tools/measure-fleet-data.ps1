<#
.SYNOPSIS
Writes the invented chats and projects that tools\measure-fleet.ps1 measures
Fleet with.

.DESCRIPTION
Everything is made up and the same every time; only the dates count from now.
The files are real files in the places Fleet reads: session files and
transcripts of Claude Code, sessions of Codex, and projects with a task list,
a roadmap, a goal plan and an agents' queue, each with a worktree. Of seven
chats one belongs to Codex.

The sizes follow the sizes (never the contents) of the files on the creator's
PC: most transcripts have about 1 MB, some 12 MB and a few 50 MB, and the
chats have files of their helpers beside them.

.EXAMPLE
powershell -NoProfile -ExecutionPolicy Bypass -File tools\measure-fleet-data.ps1 -Root C:\Temp\made -Chats 30 -Projects 6
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$Root,
    [int]$Chats = 30,
    [int]$Projects = 6,
    # How big the largest transcripts are, in MB. The others follow from it.
    [double]$LargeMB = 50
)

$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.IO;
using System.Text;

public static class MeasureData {
    static readonly UTF8Encoding Utf8 = new UTF8Encoding(false);
    static readonly string[] Verbs = { "Add", "Fix", "Move", "Test", "Write", "Clean", "Check" };
    static readonly string[] Things = { "the order page", "the price list", "the login form",
        "the nightly report", "the photo upload", "the search box", "the mail texts",
        "the address book", "the invoice export", "the help pages", "the week view" };
    const string Words = "It reads the parts one by one, writes down what it finds and says what is left. ";

    static DateTime now;
    static string root;

    public static string Slug(string path) {
        var made = new StringBuilder();
        foreach (char c in path) made.Append(char.IsLetterOrDigit(c) ? c : '-');
        return made.ToString();
    }

    static string Stamp(DateTime at) { return at.ToString("yyyy-MM-dd'T'HH:mm:ss.fff'Z'"); }

    static long Ms(DateTime at) {
        return (long)(at - new DateTime(1970, 1, 1, 0, 0, 0, DateTimeKind.Utc)).TotalMilliseconds;
    }

    static string Json(string text) { return text.Replace("\\", "\\\\").Replace("\"", "\\\""); }

    static void Text(string path, string text) {
        Directory.CreateDirectory(Path.GetDirectoryName(path));
        File.WriteAllText(path, text.Replace("\r\n", "\n"), Utf8);
    }

    // The id of a chat: always the same, and in the form of a real one.
    public static string Id(int chat) { return string.Format("00000000-0000-4000-8000-{0:d12}", chat + 1); }

    public static string Title(int chat) {
        return Verbs[chat % Verbs.Length] + " " + Things[chat % Things.Length] + " " + (chat + 1);
    }

    static string Project(int at) { return Path.Combine(root, "Code", string.Format("project-{0:d2}", at + 1)); }

    // Every fourth chat works in the project's worktree.
    static string Folder(int chat, int projects) {
        string home = Project(chat % projects);
        return chat % 4 == 3 ? Path.Combine(home, ".claude", "worktrees", "w1") : home;
    }

    // Three of five were active within the last 20 hours, the rest are older.
    static DateTime Last(int chat) {
        if (chat % 5 < 3) return now.AddMinutes(-2 - chat * 1200.0 / 200 * 0.98);
        return now.AddHours(-60 - chat % 40 * 5);
    }

    static bool Works(int chat) { return chat % 24 == 1; }

    static long Size(int chat, double largeMB) {
        double large = largeMB * 1024 * 1024;
        if (chat % 50 == 1 || chat == 7) return (long)large;
        if (chat % 14 == 3) return (long)(large / 4);
        double[] small = { 8.0, 20.0, 48.0, 120.0 };
        return (long)(large / small[chat % 4] / 2.5);
    }

    static string Call(int chat, long at, string stamp, string folder, string cut) {
        return "{\"parentUuid\":\"p" + at + "\",\"isSidechain\":false,\"message\":{\"model\":\"claude-opus-5-5\",\"id\":\"msg_" + cut + "_" + at +
            "\",\"type\":\"message\",\"role\":\"assistant\",\"content\":[{\"type\":\"tool_use\",\"id\":\"toolu_" + cut + "_" + at +
            "\",\"name\":\"Read\",\"input\":{\"file_path\":\"src/part" + at % 90 + ".rs\"}}],\"usage\":{\"input_tokens\":3,\"cache_creation_input_tokens\":" + (900 + at % 700) +
            ",\"cache_read_input_tokens\":" + (20000 + at % 1500 * 100) + ",\"output_tokens\":" + (40 + at % 300) +
            "}},\"requestId\":\"r" + at + "\",\"type\":\"assistant\",\"uuid\":\"a" + at + "\",\"timestamp\":\"" + stamp + "\",\"cwd\":\"" + folder + "\",\"gitBranch\":\"main\"}\n";
    }

    static string Said(string text, string cut, long at, string stamp, string folder) {
        return "{\"parentUuid\":\"p" + at + "\",\"isSidechain\":false,\"message\":{\"model\":\"claude-opus-5-5\",\"id\":\"msg_" + cut + "_s" + at +
            "\",\"type\":\"message\",\"role\":\"assistant\",\"content\":[{\"type\":\"text\",\"text\":\"" + text +
            "\"}],\"stop_reason\":\"end_turn\",\"usage\":{\"input_tokens\":3,\"cache_creation_input_tokens\":500,\"cache_read_input_tokens\":90000,\"output_tokens\":300}},\"requestId\":\"s" + at +
            "\",\"type\":\"assistant\",\"uuid\":\"s" + at + "\",\"timestamp\":\"" + stamp + "\",\"cwd\":\"" + folder + "\",\"gitBranch\":\"main\"}\n";
    }

    static string Asked(string text, long at, string stamp, string folder) {
        return "{\"parentUuid\":\"p" + at + "\",\"isSidechain\":false,\"promptId\":\"x" + at + "\",\"type\":\"user\",\"message\":{\"role\":\"user\",\"content\":\"" + text +
            "\"},\"origin\":{\"kind\":\"human\"},\"uuid\":\"u" + at + "\",\"timestamp\":\"" + stamp + "\",\"cwd\":\"" + folder + "\",\"gitBranch\":\"main\"}\n";
    }

    // A transcript of about `size` bytes, its lines spread over `days`.
    static void Transcript(string path, int chat, long size, DateTime last, double days, string folder, bool works, string cut) {
        Directory.CreateDirectory(Path.GetDirectoryName(path));
        string result = new StringBuilder().Insert(0, Words, 24).ToString();
        long rounds = Math.Max(1, size / 2650);
        folder = Json(folder);
        using (var file = new StreamWriter(path, false, Utf8, 1 << 20)) {
            for (long at = 0; at < rounds; at++) {
                string stamp = Stamp(last.AddDays(-days * (rounds - at) / rounds));
                if (at % 40 == 0) file.Write(Asked("Go on with part " + at / 40 + ".", at, stamp, folder));
                file.Write(Call(chat, at, stamp, folder, cut));
                file.Write("{\"parentUuid\":\"a" + at + "\",\"isSidechain\":false,\"type\":\"user\",\"message\":{\"role\":\"user\",\"content\":[{\"type\":\"tool_result\",\"tool_use_id\":\"toolu_" + cut + "_" + at +
                    "\",\"content\":\"" + result + "\"}]},\"uuid\":\"t" + at + "\",\"timestamp\":\"" + stamp + "\"}\n");
                if (at % 40 == 39) file.Write(Said("Part " + at / 40 + " is ready. " + Words, cut, at, stamp, folder));
            }
            file.Write(Asked("Finish the last part.", rounds, Stamp(last.AddMinutes(-1)), folder));
            if (works) file.Write(Call(chat, rounds + 1, Stamp(last), folder, cut));
            else file.Write(Said("The last part is ready. " + Words + "One question is left for the next time.", cut, rounds + 1, Stamp(last), folder));
        }
        File.SetLastWriteTimeUtc(path, last);
    }

    static void Claude(int chat, int projects, double largeMB) {
        string id = Id(chat), folder = Folder(chat, projects);
        DateTime last = Last(chat);
        bool works = Works(chat);
        if (works) last = now.AddSeconds(-20 - chat);
        long size = Size(chat, largeMB);
        double days = chat % 5 == 0 ? 6 : 1;
        string logs = Path.Combine(root, "Home", ".claude", "projects", Slug(folder));
        Transcript(Path.Combine(logs, id + ".jsonl"), chat, size, last, days, folder, works, "c" + chat);
        // The files of its helpers.
        int helpers = size > largeMB * 200000 ? 6 : chat % 5 == 0 ? 2 : 0;
        for (int at = 0; at < helpers; at++)
            Transcript(Path.Combine(logs, id, "subagents", "agent-" + chat + "-" + at + ".jsonl"), chat,
                (long)(largeMB * 1024 * 1024 / 50), last.AddMinutes(-10 * at - 5), 0.1, folder, false, "h" + chat + "x" + at);
        var made = new StringBuilder("{");
        made.AppendFormat("\"sessionId\":\"local_{0}\",\"cliSessionId\":\"{0}\",\"title\":\"{1}\",\"cwd\":\"{2}\",\"originCwd\":\"{3}\",", id, Title(chat), Json(folder), Json(Project(chat % projects)));
        made.AppendFormat("\"branch\":\"main\",\"model\":\"claude-opus-5-5\",\"isArchived\":false,\"createdAt\":{0},\"lastFocusedAt\":{1},", Ms(last.AddDays(-days)), Ms(last.AddMinutes(-5)));
        made.AppendFormat("\"latestUserFrameAt\":{0},\"lastTurnEdgeAt\":{1},\"lastActivityAt\":{1},", Ms(last.AddMinutes(-1)), Ms(last));
        if (works) made.AppendFormat("\"turnOpenAt\":{0},", Ms(last.AddMinutes(-1)));
        // The long lists of tools that such a file holds.
        made.Append("\"tools\":\"").Append('x', chat % 10 == 0 ? 400000 : 100000).Append("\"}");
        string path = Path.Combine(root, "Roaming", "Claude", "claude-code-sessions", "account", "space", "local_" + id + ".json");
        Text(path, made.ToString());
        File.SetLastWriteTimeUtc(path, last);
    }

    static string Line(DateTime at, string type, string payload) {
        return "{\"timestamp\":\"" + Stamp(at) + "\",\"type\":\"" + type + "\",\"payload\":" + payload + "}\n";
    }

    static void Codex(int chat, int projects, double largeMB) {
        string id = Id(chat);
        DateTime last = Last(chat), from = last.AddHours(-3);
        string path = Path.Combine(root, "Home", ".codex", "sessions", from.ToString("yyyy"), from.ToString("MM"), from.ToString("dd"),
            "rollout-" + from.ToString("yyyy-MM-dd'T'HH-mm-ss") + "-" + id + ".jsonl");
        Directory.CreateDirectory(Path.GetDirectoryName(path));
        long rounds = Math.Max(1, Size(chat, largeMB) / 5 / 2100);
        string output = new StringBuilder().Insert(0, Words, 24).ToString();
        using (var file = new StreamWriter(path, false, Utf8, 1 << 20)) {
            file.Write(Line(from, "session_meta", "{\"id\":\"" + id + "\",\"timestamp\":\"" + Stamp(from) + "\",\"cwd\":\"" + Json(Folder(chat, projects)) + "\",\"originator\":\"codex-tui\"}"));
            file.Write(Line(from, "turn_context", "{\"model\":\"gpt-6-luna\"}"));
            file.Write(Line(from, "event_msg", "{\"type\":\"task_started\",\"model_context_window\":200000}"));
            file.Write(Line(from, "response_item", "{\"type\":\"message\",\"role\":\"user\",\"content\":[{\"type\":\"input_text\",\"text\":\"" + Title(chat) + "\"}]}"));
            file.Write(Line(from, "event_msg", "{\"type\":\"user_message\",\"message\":\"" + Title(chat) + "\"}"));
            for (long at = 0; at < rounds; at++) {
                DateTime when = from.AddHours(2.9 * at / rounds);
                file.Write(Line(when, "response_item", "{\"type\":\"function_call\",\"name\":\"shell\",\"arguments\":\"{}\",\"call_id\":\"call_" + at + "\"}"));
                file.Write(Line(when, "response_item", "{\"type\":\"function_call_output\",\"call_id\":\"call_" + at + "\",\"output\":\"" + output + "\"}"));
            }
            file.Write(Line(last, "event_msg", "{\"type\":\"token_count\",\"info\":{\"last_token_usage\":{\"input_tokens\":52000},\"model_context_window\":200000}}"));
            file.Write(Line(last, "event_msg", "{\"type\":\"task_complete\",\"last_agent_message\":\"The part is ready.\"}"));
        }
        File.SetLastWriteTimeUtc(path, last);
    }

    static void Docs(string home, int project) {
        string docs = Path.Combine(home, "docs"), day = now.ToString("yyyy-MM-dd");
        var tasks = new StringBuilder("# Tasks on you: Project " + (project + 1) + "\n\nUpdated: " + day + ".\n\nNext number: 40\n\n## Open\n\n");
        for (int at = 1; at <= 14; at++) {
            tasks.Append("### " + at + ". Try " + Things[(project + at) % Things.Length] + " (about " + (at % 9 + 1) + " minutes)\n\n");
            tasks.Append("- **State:** " + (at % 3 == 0 ? "Wait: the next version" : "Ready") + "\n- **You do:** open the page and look at it\n\n");
            for (int step = 1; step <= 12; step++)
                tasks.Append("- [" + (step < 4 ? "x" : " ") + "] " + step + ". Open part " + step + " and press **Next**.\n  You see: the page of part " + step + " with a list of ten lines.\n");
            tasks.Append("\n**Done when:** every step works.\n\n<details><summary>Why and history</summary>\n\n" + Words + "\n\n</details>\n\n");
        }
        Text(Path.Combine(docs, "my-tasks.md"), tasks.ToString());
        var road = new StringBuilder("# Roadmap: Project " + (project + 1) + "\n\nProject: Project " + (project + 1) + "\nCurrent stage: A3 (part 3)\nUpdated: " + day +
            "\n\n## Goal plans\n\n1. \uD83D\uDFE1 **G1 'The parts are quick'** \u00B7 4 of 9 tasks done \u00B7 [plan](goal-plans/g1-parts.md)\n");
        string[] tracks = { "A", "B", "C" };
        foreach (string track in tracks) {
            road.Append("\n# Track " + track + ": The parts of " + track + "\n");
            for (int stage = 1; stage <= 9; stage++) {
                string state = stage < 3 ? "done, " + now.AddDays(-20 + stage).ToString("yyyy-MM-dd") : stage == 3 ? "current" : stage < 6 ? "planned" : "draft";
                road.Append("\n## Stage " + track + stage + ": Part " + stage + "\n\nStatus: " + state + "\nGoal: " + Words + "\nDone when:\n");
                for (int point = 1; point <= 5; point++)
                    road.Append("- [" + (stage < 3 || (stage == 3 && point < 3) ? "x" : " ") + "] Point " + point + " of this part holds on every page\n");
            }
        }
        Text(Path.Combine(docs, "roadmap.md"), road.ToString());
        Text(Path.Combine(docs, "roadmap-history.md"), "# Roadmap history\n\n## v2 \u2014 " + day + "\n");
        Text(Path.Combine(docs, "goal-plans", "g1-parts.md"), "# Goal plan G1 'The parts are quick'\n\n> **\uD83D\uDFE1 Active** \u00B7 **4 of 9 tasks done**\n> **Goal:** Every part opens at once.\n\n## Waits for you\n\nNothing.\n");
        var queue = new StringBuilder("# Agents tasks queue: Project " + (project + 1) + "\n\nUpdated " + day + " \u00B7 roadmap v2\n\n## Queue\n");
        for (int at = 1; at <= 12; at++)
            queue.Append("\n### Q" + at + ". Make part " + at + " quick\n- Stage: A3 'Part 3'\n- State: ready\n- Size: S\n");
        Text(Path.Combine(docs, "agents-tasks-queue.md"), queue.ToString());
        Text(Path.Combine(docs, "agents-tasks-log", day.Substring(0, 7) + ".md"), "# Agents tasks log\n\n### Q0. The first part \u00B7 done " + day + " 08:05\n- Result: merged\n");
    }

    public static void Make(string folder, int chats, int projects, double largeMB) {
        root = folder;
        now = DateTime.UtcNow;
        for (int at = 0; at < projects; at++) {
            string home = Project(at), tree = Path.Combine(home, ".claude", "worktrees", "w1");
            Text(Path.Combine(home, ".git", "HEAD"), "ref: refs/heads/main\n");
            Text(Path.Combine(home, ".git", "worktrees", "w1", "gitdir"), Path.Combine(tree, ".git") + "\n");
            Text(Path.Combine(tree, ".git"), "gitdir: " + Path.Combine(home, ".git", "worktrees", "w1") + "\n");
            Docs(home, at);
            Docs(tree, at);
        }
        System.Threading.Tasks.Parallel.For(0, chats, chat => {
            if (chat % 7 == 5) Codex(chat, projects, largeMB); else Claude(chat, projects, largeMB);
        });
    }
}
'@

foreach ($folder in 'Home\.claude\projects', 'Roaming\Claude\claude-code-sessions\account\space', 'Home\.codex\sessions', 'Code') {
    New-Item -ItemType Directory -Force (Join-Path $Root $folder) | Out-Null
}
[MeasureData]::Make((Resolve-Path $Root).ProviderPath, $Chats, $Projects, $LargeMB)
