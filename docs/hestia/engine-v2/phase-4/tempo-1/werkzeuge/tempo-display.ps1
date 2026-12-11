param(
    [Parameter(Mandatory = $true)]
    [int] $BrowserPid,

    [Parameter(Mandatory = $true)]
    [string] $TitleMarker
)

$ErrorActionPreference = 'Stop'

$source = @'
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;

public static class TempoDisplayProbe
{
    [StructLayout(LayoutKind.Sequential)]
    public struct Rect { public int Left, Top, Right, Bottom; }

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    public struct MonitorInfoEx
    {
        public int Size;
        public Rect Monitor;
        public Rect Work;
        public uint Flags;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)]
        public string Device;
    }

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    public struct DevMode
    {
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)]
        public string DeviceName;
        public short SpecVersion, DriverVersion, Size, DriverExtra;
        public int Fields, PositionX, PositionY, DisplayOrientation, DisplayFixedOutput;
        public short Color, Duplex, YResolution, TTOption, Collate;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)]
        public string FormName;
        public short LogPixels;
        public int BitsPerPixel, Width, Height, DisplayFlags, DisplayFrequency;
        public int ICMMethod, ICMIntent, MediaType, DitherType, Reserved1, Reserved2, PanningWidth, PanningHeight;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct Luid { public uint LowPart; public int HighPart; }
    [StructLayout(LayoutKind.Sequential)]
    public struct Rational { public uint Numerator, Denominator; }
    [StructLayout(LayoutKind.Sequential)]
    public struct SourceInfo { public Luid AdapterId; public uint Id, ModeInfoIndex, StatusFlags; }
    [StructLayout(LayoutKind.Sequential)]
    public struct TargetInfo
    {
        public Luid AdapterId; public uint Id, ModeInfoIndex, OutputTechnology, Rotation, Scaling;
        public Rational RefreshRate; public uint ScanLineOrdering;
        [MarshalAs(UnmanagedType.Bool)] public bool TargetAvailable;
        public uint StatusFlags;
    }
    [StructLayout(LayoutKind.Sequential)]
    public struct PathInfo { public SourceInfo Source; public TargetInfo Target; public uint Flags; }
    [StructLayout(LayoutKind.Explicit, Size = 48)]
    public struct ModeUnion { [FieldOffset(0)] public ulong First; }
    [StructLayout(LayoutKind.Sequential)]
    public struct ModeInfo { public uint InfoType, Id; public Luid AdapterId; public ModeUnion Mode; }

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    public struct DeviceInfoHeader { public uint Type, Size; public Luid AdapterId; public uint Id; }
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    public struct SourceName { public DeviceInfoHeader Header; [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string GdiDeviceName; }
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    public struct TargetName
    {
        public DeviceInfoHeader Header; public uint Flags, OutputTechnology;
        public ushort EdidManufacturerId, EdidProductCodeId; public uint ConnectorInstance;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 64)] public string MonitorFriendlyName;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 128)] public string MonitorDevicePath;
    }
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    public struct DisplayDevice
    {
        public int Size;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string DeviceName;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 128)] public string DeviceString;
        public int StateFlags;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 128)] public string DeviceId;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 128)] public string DeviceKey;
    }

    public delegate bool EnumWindowsProc(IntPtr hwnd, IntPtr data);
    [DllImport("user32.dll")] private static extern bool EnumWindows(EnumWindowsProc callback, IntPtr data);
    [DllImport("user32.dll", SetLastError = true)] private static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint processId);
    [DllImport("user32.dll", EntryPoint = "GetWindowTextW", CharSet = CharSet.Unicode)] private static extern int GetWindowText(IntPtr hwnd, StringBuilder text, int maxCount);
    [DllImport("user32.dll")] private static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32.dll")] private static extern bool IsIconic(IntPtr hwnd);
    [DllImport("user32.dll")] private static extern IntPtr GetForegroundWindow();
    [DllImport("dwmapi.dll", SetLastError = true)] private static extern int DwmGetWindowAttribute(IntPtr hwnd, int attribute, out int value, int size);
    [DllImport("user32.dll")] private static extern IntPtr MonitorFromWindow(IntPtr hwnd, uint flags);
    [DllImport("user32.dll", EntryPoint = "GetMonitorInfoW", CharSet = CharSet.Unicode, SetLastError = true)] private static extern bool GetMonitorInfo(IntPtr monitor, ref MonitorInfoEx info);
    [DllImport("user32.dll", EntryPoint = "EnumDisplaySettingsW", CharSet = CharSet.Unicode)] private static extern bool EnumDisplaySettings(string device, int mode, ref DevMode settings);
    [DllImport("user32.dll", EntryPoint = "EnumDisplayDevicesW", CharSet = CharSet.Unicode)] private static extern bool EnumDisplayDevices(string device, uint index, ref DisplayDevice output, uint flags);
    [DllImport("user32.dll")] private static extern int GetDisplayConfigBufferSizes(uint flags, out uint pathCount, out uint modeCount);
    [DllImport("user32.dll")] private static extern int QueryDisplayConfig(uint flags, ref uint pathCount, [In, Out] PathInfo[] paths, ref uint modeCount, [In, Out] ModeInfo[] modes, IntPtr topologyId);
    [DllImport("user32.dll")] private static extern int DisplayConfigGetDeviceInfo(ref SourceName data);
    [DllImport("user32.dll", EntryPoint = "DisplayConfigGetDeviceInfo")] private static extern int DisplayConfigGetTargetName(ref TargetName data);

    public static object Snapshot(int browserPid, string titleMarker)
    {
        IntPtr matchedWindow = IntPtr.Zero;
        string matchedTitle = null;
        int matchCount = 0;

        EnumWindows((hwnd, data) =>
        {
            uint ownerPid;
            GetWindowThreadProcessId(hwnd, out ownerPid);
            if (ownerPid != browserPid || !IsWindowVisible(hwnd)) return true;
            var title = new StringBuilder(512);
            GetWindowText(hwnd, title, title.Capacity);
            if (title.ToString().IndexOf(titleMarker, StringComparison.Ordinal) >= 0)
            {
                matchedWindow = hwnd;
                matchedTitle = title.ToString();
                matchCount++;
            }
            return true;
        }, IntPtr.Zero);

        if (matchCount != 1)
            return new { error = "Matched Chrome HWND count: " + matchCount };

        IntPtr foregroundWindow = GetForegroundWindow();
        int cloaked = 0;
        int cloakHr = DwmGetWindowAttribute(matchedWindow, 14, out cloaked, Marshal.SizeOf(typeof(int)));
        IntPtr monitor = MonitorFromWindow(matchedWindow, 2);
        var monitorInfo = new MonitorInfoEx { Size = Marshal.SizeOf(typeof(MonitorInfoEx)) };
        GetMonitorInfo(monitor, ref monitorInfo);

        var currentMode = new DevMode { Size = (short)Marshal.SizeOf(typeof(DevMode)) };
        bool haveCurrentMode = EnumDisplaySettings(monitorInfo.Device, -1, ref currentMode);
        var supportedHz = new SortedSet<int>();
        if (haveCurrentMode)
        {
            for (int i = 0; i < 256; i++)
            {
                var mode = new DevMode { Size = (short)Marshal.SizeOf(typeof(DevMode)) };
                if (!EnumDisplaySettings(monitorInfo.Device, i, ref mode)) break;
                if (mode.Width == currentMode.Width && mode.Height == currentMode.Height)
                    supportedHz.Add(mode.DisplayFrequency);
            }
        }

        string adapterDesc = null;
        for (uint i = 0; i < 32; i++)
        {
            var dev = new DisplayDevice { Size = Marshal.SizeOf(typeof(DisplayDevice)) };
            if (!EnumDisplayDevices(null, i, ref dev, 0)) break;
            if (String.Equals(dev.DeviceName, monitorInfo.Device, StringComparison.OrdinalIgnoreCase))
            {
                adapterDesc = dev.DeviceString;
                break;
            }
        }

        uint pathCount, modeCount;
        var activePaths = new List<object>();
        if (GetDisplayConfigBufferSizes(2, out pathCount, out modeCount) == 0)
        {
            var paths = new PathInfo[pathCount];
            var modes = new ModeInfo[modeCount];
            if (QueryDisplayConfig(2, ref pathCount, paths, ref modeCount, modes, IntPtr.Zero) == 0)
            {
                for (int i = 0; i < pathCount; i++)
                {
                    var src = new SourceName();
                    src.Header.Type = 1; src.Header.Size = (uint)Marshal.SizeOf(typeof(SourceName));
                    src.Header.AdapterId = paths[i].Source.AdapterId; src.Header.Id = paths[i].Source.Id;
                    int sErr = DisplayConfigGetDeviceInfo(ref src);

                    var tgt = new TargetName();
                    tgt.Header.Type = 2; tgt.Header.Size = (uint)Marshal.SizeOf(typeof(TargetName));
                    tgt.Header.AdapterId = paths[i].Target.AdapterId; tgt.Header.Id = paths[i].Target.Id;
                    int tErr = DisplayConfigGetTargetName(ref tgt);

                    double hz = paths[i].Target.RefreshRate.Denominator == 0 ? 0
                        : (double)paths[i].Target.RefreshRate.Numerator / paths[i].Target.RefreshRate.Denominator;
                    activePaths.Add(new
                    {
                        sourceGdi = sErr == 0 ? src.GdiDeviceName : null,
                        refreshHz = hz,
                        monitorName = tErr == 0 ? tgt.MonitorFriendlyName : null
                    });
                }
            }
        }

        return new
        {
            hwnd = "0x" + matchedWindow.ToInt64().ToString("X"),
            title = matchedTitle,
            windowVisible = IsWindowVisible(matchedWindow),
            windowMinimized = IsIconic(matchedWindow),
            windowIsForeground = foregroundWindow == matchedWindow,
            windowCloaked = cloakHr == 0 ? (bool?)(cloaked != 0) : null,
            monitorDevice = monitorInfo.Device,
            adapterDescription = adapterDesc,
            width = haveCurrentMode ? currentMode.Width : 0,
            height = haveCurrentMode ? currentMode.Height : 0,
            frequencyHz = haveCurrentMode ? currentMode.DisplayFrequency : 0,
            supportedHz = new List<int>(supportedHz),
            activePaths
        };
    }
}
'@

Add-Type -TypeDefinition $source -ErrorAction Stop | Out-Null
[TempoDisplayProbe]::Snapshot($BrowserPid, $TitleMarker) | ConvertTo-Json -Depth 6 -Compress
