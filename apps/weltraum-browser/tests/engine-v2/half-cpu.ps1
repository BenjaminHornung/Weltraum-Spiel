param([int]$TestPid, [int]$RendererPid, [int]$WorkerTid)
$ErrorActionPreference = 'Stop'

# The trace supplies the OS thread ID. Only a renderer descended from this Playwright worker qualifies.
$renderer = Get-CimInstance Win32_Process -Filter "ProcessId=$RendererPid"
if ($renderer.Name -ne 'chrome.exe' -or $renderer.CommandLine -notmatch '(?:^|\s)--type=renderer(?:\s|$)') {
    throw 'Expected the owned Chrome renderer'
}
$ancestor = $renderer
while ($ancestor -and $ancestor.ProcessId -ne $TestPid) {
    $parent = Get-CimInstance Win32_Process -Filter "ProcessId=$($ancestor.ParentProcessId)"
    if ($parent -and $parent.CreationDate -gt $ancestor.CreationDate) { throw 'Process ancestry changed' }
    $ancestor = $parent
}
if (-not $ancestor) { throw 'Renderer does not belong to the Playwright test' }

Add-Type -TypeDefinition @'
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
using System.Threading.Tasks;

public static class WorkerCpuLimit {
    [DllImport("kernel32.dll", SetLastError=true)]
    static extern IntPtr OpenThread(uint access, bool inherit, uint id);
    [DllImport("kernel32.dll")]
    static extern uint GetProcessIdOfThread(IntPtr thread);
    [DllImport("kernel32.dll", SetLastError=true)]
    static extern uint SuspendThread(IntPtr thread);
    [DllImport("kernel32.dll", SetLastError=true)]
    static extern uint ResumeThread(IntPtr thread);
    [DllImport("kernel32.dll", SetLastError=true)]
    static extern IntPtr CreateWaitableTimerExW(IntPtr attributes, IntPtr name, uint flags, uint access);
    [DllImport("kernel32.dll", SetLastError=true)]
    static extern bool SetWaitableTimer(IntPtr timer, ref long due, int period, IntPtr callback, IntPtr arg, bool resume);
    [DllImport("kernel32.dll", SetLastError=true)]
    static extern uint WaitForSingleObject(IntPtr handle, uint timeout);
    [DllImport("kernel32.dll")]
    static extern bool CloseHandle(IntPtr handle);

    static void WaitSlice(IntPtr timer) {
        long due = -10000; // 1 ms, relative to now, in units of 100 ns.
        if (!SetWaitableTimer(timer, ref due, 0, IntPtr.Zero, IntPtr.Zero, false))
            throw new Win32Exception();
        if (WaitForSingleObject(timer, 1000) != 0) throw new TimeoutException("Worker slice timer failed");
    }

    public static void Run(uint renderer, uint tid) {
        IntPtr thread = OpenThread(0x0802, false, tid); // QUERY_LIMITED_INFORMATION | SUSPEND_RESUME
        if (thread == IntPtr.Zero) throw new Win32Exception();
        try {
            if (GetProcessIdOfThread(thread) != renderer) throw new InvalidOperationException("Thread owner changed");
            IntPtr timer = CreateWaitableTimerExW(IntPtr.Zero, IntPtr.Zero, 2, 0x00100002);
            if (timer == IntPtr.Zero) throw new Win32Exception();
            try {
                var stop = Task.Run(() => Console.In.ReadLine());
                Console.WriteLine("RUNNING");
                Console.Out.Flush();
                while (!stop.IsCompleted) {
                    WaitSlice(timer);
                    if (SuspendThread(thread) == uint.MaxValue) throw new Win32Exception();
                    try { WaitSlice(timer); }
                    finally { if (ResumeThread(thread) == uint.MaxValue) throw new Win32Exception(); }
                }
            } finally { CloseHandle(timer); }
        } finally { CloseHandle(thread); }
    }
}
'@
[WorkerCpuLimit]::Run($RendererPid, $WorkerTid)
