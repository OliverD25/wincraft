<#
.SYNOPSIS
Watches that no window of a test copy comes to the user's taskbar.

.DESCRIPTION
For the tools that start test copies while the user works. Load it with a dot,
then:

    $watch = Start-TaskbarWatch $root      # before the first copy starts
    $came = @(Stop-TaskbarWatch $watch)    # after the last one ended
    if (Test-TaskbarWatch $came) { ... the tool fails ... }

An exe from before Fleet 0.18.2 and WinCraft 0.36.1 still gets a button.

Windows tells it about every window that shows, and four times a second it
looks at all windows. It counts a window of an exe under $root that Windows
gives a taskbar button and an Alt+Tab entry: a visible one that is no tool
window, and has no owner or asks for a button. It only looks.
#>
if (-not ('TaskbarWatch' -as [type])) {
    Add-Type -TypeDefinition @'
using System; using System.Collections.Generic; using System.Runtime.InteropServices; using System.Text; using System.Threading;
public class TaskbarWatch {
    delegate void Event(IntPtr hook, uint what, IntPtr window, int part, int child, uint thread, uint time);
    delegate bool Each(IntPtr window, IntPtr data);
    [StructLayout(LayoutKind.Sequential)] struct Rect { public int L, T, R, B; }
    [StructLayout(LayoutKind.Sequential)] struct Msg { public IntPtr w; public uint m; public IntPtr a, b; public uint t; public int x, y; public uint p; }
    [DllImport("user32.dll")] static extern IntPtr SetWinEventHook(uint from, uint to, IntPtr module, Event call, uint process, uint thread, uint flags);
    [DllImport("user32.dll")] static extern bool UnhookWinEvent(IntPtr hook);
    [DllImport("user32.dll")] static extern bool PeekMessageW(out Msg m, IntPtr w, uint from, uint to, uint remove);
    [DllImport("user32.dll")] static extern uint MsgWaitForMultipleObjects(uint n, IntPtr handles, bool all, uint ms, uint mask);
    [DllImport("user32.dll")] static extern bool EnumWindows(Each each, IntPtr data);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr w);
    [DllImport("user32.dll")] static extern IntPtr GetWindow(IntPtr w, uint which);
    [DllImport("user32.dll")] static extern int GetWindowLongW(IntPtr w, int which);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr w, out Rect r);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int InternalGetWindowText(IntPtr w, StringBuilder text, int size);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr w, out uint process);
    [DllImport("kernel32.dll")] static extern IntPtr OpenProcess(uint access, bool inherit, uint id);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern bool QueryFullProcessImageNameW(IntPtr p, uint flags, StringBuilder name, ref int size);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);

    readonly string root; readonly Thread thread; volatile bool stop;
    readonly Dictionary<string, int> came = new Dictionary<string, int>();
    readonly HashSet<IntPtr> now = new HashSet<IntPtr>();

    public TaskbarWatch(string root) {
        this.root = root.TrimEnd('\\') + "\\";
        thread = new Thread(Run); thread.IsBackground = true; thread.Start();
    }

    // Which windows came, and how often.
    public string[] Stop() {
        stop = true; thread.Join(2500);
        var all = new List<string>();
        lock (came) foreach (var one in came) all.Add(one.Key + ", " + one.Value + " times");
        return all.ToArray();
    }

    void Run() {
        Event call = (hook, what, window, part, child, t, time) => { if (part == 0 && child == 0) Look(window); };
        var hooks = new[] { SetWinEventHook(0x8002, 0x8002, IntPtr.Zero, call, 0, 0, 0), SetWinEventHook(0x8018, 0x8018, IntPtr.Zero, call, 0, 0, 0) };
        Msg m;
        while (!stop) {
            MsgWaitForMultipleObjects(0, IntPtr.Zero, false, 250, 0x4FF);
            while (PeekMessageW(out m, IntPtr.Zero, 0, 0, 1)) { }
            EnumWindows((window, data) => { Look(window); return true; }, IntPtr.Zero);
        }
        foreach (var hook in hooks) UnhookWinEvent(hook);
        GC.KeepAlive(call);
    }

    void Look(IntPtr window) {
        int style = GetWindowLongW(window, -20);
        bool button = IsWindowVisible(window) && (style & 0x80) == 0 && ((style & 0x40000) != 0 || GetWindow(window, 4) == IntPtr.Zero);
        if (!button) { now.Remove(window); return; }
        if (now.Contains(window) || !IsOurs(window)) return;
        now.Add(window);
        Rect r; GetWindowRect(window, out r);
        var title = new StringBuilder(80); InternalGetWindowText(window, title, title.Capacity);
        string name = "\"" + title + "\" " + (r.R - r.L) + " x " + (r.B - r.T);
        lock (came) { int times; came.TryGetValue(name, out times); came[name] = times + 1; }
    }

    bool IsOurs(IntPtr window) {
        uint id; GetWindowThreadProcessId(window, out id);
        IntPtr process = OpenProcess(0x1000, false, id);
        if (process == IntPtr.Zero) return false;
        var path = new StringBuilder(1024); int size = path.Capacity;
        bool read = QueryFullProcessImageNameW(process, 0, path, ref size);
        CloseHandle(process);
        return read && path.ToString().StartsWith(root, StringComparison.OrdinalIgnoreCase);
    }
}
'@
}

function Start-TaskbarWatch([string]$Root) { New-Object TaskbarWatch $Root }

function Stop-TaskbarWatch($Watch) { $Watch.Stop() }

# Says what came; true when something did.
function Test-TaskbarWatch([string[]]$Came) {
    if (-not $Came) { return $false }
    Write-Host "FAIL  a window of a test copy came to the taskbar: $($Came -join '; ')"
    $true
}
