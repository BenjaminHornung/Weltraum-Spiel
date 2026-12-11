param(
    [Parameter(Mandatory = $true)]
    [ValidateRange(1, [int]::MaxValue)]
    [int] $BrowserPid,

    [Parameter(Mandatory = $true)]
    [ValidateNotNullOrEmpty()]
    [string] $TitleMarker
)

$ErrorActionPreference = 'Stop'

$source = @'
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;

public static class N11MonitorProbe
{
    [StructLayout(LayoutKind.Sequential)]
    public struct Rect
    {
        public int Left;
        public int Top;
        public int Right;
        public int Bottom;
    }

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

        public short SpecVersion;
        public short DriverVersion;
        public short Size;
        public short DriverExtra;
        public int Fields;
        public int PositionX;
        public int PositionY;
        public int DisplayOrientation;
        public int DisplayFixedOutput;
        public short Color;
        public short Duplex;
        public short YResolution;
        public short TTOption;
        public short Collate;

        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)]
        public string FormName;

        public short LogPixels;
        public int BitsPerPixel;
        public int Width;
        public int Height;
        public int DisplayFlags;
        public int DisplayFrequency;
        public int ICMMethod;
        public int ICMIntent;
        public int MediaType;
        public int DitherType;
        public int Reserved1;
        public int Reserved2;
        public int PanningWidth;
        public int PanningHeight;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct Luid
    {
        public uint LowPart;
        public int HighPart;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct Rational
    {
        public uint Numerator;
        public uint Denominator;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct SourceInfo
    {
        public Luid AdapterId;
        public uint Id;
        public uint ModeInfoIndex;
        public uint StatusFlags;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct TargetInfo
    {
        public Luid AdapterId;
        public uint Id;
        public uint ModeInfoIndex;
        public uint OutputTechnology;
        public uint Rotation;
        public uint Scaling;
        public Rational RefreshRate;
        public uint ScanLineOrdering;

        [MarshalAs(UnmanagedType.Bool)]
        public bool TargetAvailable;

        public uint StatusFlags;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct PathInfo
    {
        public SourceInfo Source;
        public TargetInfo Target;
        public uint Flags;
    }

    [StructLayout(LayoutKind.Explicit, Size = 48)]
    public struct ModeUnion
    {
        [FieldOffset(0)]
        public ulong First;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct ModeInfo
    {
        public uint InfoType;
        public uint Id;
        public Luid AdapterId;
        public ModeUnion Mode;
    }

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    public struct DeviceInfoHeader
    {
        public uint Type;
        public uint Size;
        public Luid AdapterId;
        public uint Id;
    }

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    public struct SourceName
    {
        public DeviceInfoHeader Header;

        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)]
        public string GdiDeviceName;
    }

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    public struct TargetName
    {
        public DeviceInfoHeader Header;
        public uint Flags;
        public uint OutputTechnology;
        public ushort EdidManufacturerId;
        public ushort EdidProductCodeId;
        public uint ConnectorInstance;

        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 64)]
        public string MonitorFriendlyName;

        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 128)]
        public string MonitorDevicePath;
    }

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    public struct DisplayDevice
    {
        public int Size;

        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)]
        public string DeviceName;

        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 128)]
        public string DeviceString;

        public int StateFlags;

        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 128)]
        public string DeviceId;

        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 128)]
        public string DeviceKey;
    }

    public delegate bool EnumWindowsProc(IntPtr hwnd, IntPtr data);

    [DllImport("user32.dll")]
    private static extern bool EnumWindows(EnumWindowsProc callback, IntPtr data);

    [DllImport("user32.dll", SetLastError = true)]
    private static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint processId);

    [DllImport("user32.dll", EntryPoint = "GetWindowTextW", CharSet = CharSet.Unicode)]
    private static extern int GetWindowText(IntPtr hwnd, StringBuilder text, int maxCount);

    [DllImport("user32.dll")]
    private static extern bool IsWindowVisible(IntPtr hwnd);

    [DllImport("user32.dll")]
    private static extern bool IsIconic(IntPtr hwnd);

    [DllImport("user32.dll")]
    private static extern IntPtr GetForegroundWindow();

    [DllImport("dwmapi.dll", SetLastError = true)]
    private static extern int DwmGetWindowAttribute(IntPtr hwnd, int attribute, out int value, int size);

    [DllImport("user32.dll")]
    private static extern IntPtr MonitorFromWindow(IntPtr hwnd, uint flags);

    [DllImport("user32.dll", EntryPoint = "GetMonitorInfoW", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern bool GetMonitorInfo(IntPtr monitor, ref MonitorInfoEx info);

    [DllImport("user32.dll", EntryPoint = "EnumDisplaySettingsW", CharSet = CharSet.Unicode)]
    private static extern bool EnumDisplaySettings(string device, int mode, ref DevMode settings);

    [DllImport("user32.dll", EntryPoint = "EnumDisplayDevicesW", CharSet = CharSet.Unicode)]
    private static extern bool EnumDisplayDevices(string device, uint index, ref DisplayDevice output, uint flags);

    [DllImport("user32.dll", EntryPoint = "GetDisplayConfigBufferSizes")]
    private static extern int GetDisplayConfigBufferSizes(uint flags, out uint pathCount, out uint modeCount);

    [DllImport("user32.dll", EntryPoint = "QueryDisplayConfig")]
    private static extern int QueryDisplayConfig(
        uint flags,
        ref uint pathCount,
        [In, Out] PathInfo[] paths,
        ref uint modeCount,
        [In, Out] ModeInfo[] modes,
        IntPtr topologyId);

    [DllImport("user32.dll", EntryPoint = "DisplayConfigGetDeviceInfo")]
    private static extern int GetSourceName(ref SourceName data);

    [DllImport("user32.dll", EntryPoint = "DisplayConfigGetDeviceInfo")]
    private static extern int GetTargetName(ref TargetName data);

    public static object Snapshot(int browserPid, string titleMarker)
    {
        IntPtr matchedWindow = IntPtr.Zero;
        string matchedTitle = null;
        uint matchedPid = 0;
        int matchCount = 0;

        EnumWindows((hwnd, data) =>
        {
            uint ownerPid;
            GetWindowThreadProcessId(hwnd, out ownerPid);
            if (ownerPid != browserPid || !IsWindowVisible(hwnd))
                return true;

            var title = new StringBuilder(512);
            GetWindowText(hwnd, title, title.Capacity);
            if (title.ToString().IndexOf(titleMarker, StringComparison.Ordinal) >= 0)
            {
                matchedWindow = hwnd;
                matchedPid = ownerPid;
                matchedTitle = title.ToString();
                matchCount++;
            }
            return true;
        }, IntPtr.Zero);

        if (matchCount != 1)
            throw new InvalidOperationException("Expected exactly one visible Chrome HWND for the CDP browser PID and title marker; found " + matchCount);

        IntPtr foregroundWindow = GetForegroundWindow();
        uint foregroundPid;
        GetWindowThreadProcessId(foregroundWindow, out foregroundPid);
        var foregroundTitle = new StringBuilder(512);
        GetWindowText(foregroundWindow, foregroundTitle, foregroundTitle.Capacity);
        int cloaked = 0;
        int cloakQueryHresult = DwmGetWindowAttribute(matchedWindow, 14, out cloaked, Marshal.SizeOf(typeof(int)));

        // MONITOR_DEFAULTTONEAREST = 2: associate the real window with its nearest monitor.
        IntPtr monitor = MonitorFromWindow(matchedWindow, 2);
        var monitorInfo = new MonitorInfoEx();
        monitorInfo.Size = Marshal.SizeOf(typeof(MonitorInfoEx));
        if (!GetMonitorInfo(monitor, ref monitorInfo))
            throw new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error());

        var currentMode = new DevMode();
        currentMode.Size = (short)Marshal.SizeOf(typeof(DevMode));
        bool haveCurrentMode = EnumDisplaySettings(monitorInfo.Device, -1, ref currentMode);
        var supportedFrequencies = new SortedSet<int>();
        if (haveCurrentMode)
        {
            for (int modeIndex = 0; modeIndex < 256; modeIndex++)
            {
                var mode = new DevMode();
                mode.Size = (short)Marshal.SizeOf(typeof(DevMode));
                if (!EnumDisplaySettings(monitorInfo.Device, modeIndex, ref mode))
                    break;
                if (mode.Width == currentMode.Width && mode.Height == currentMode.Height)
                    supportedFrequencies.Add(mode.DisplayFrequency);
            }
        }

        string adapterDescription = null;
        string adapterId = null;
        for (uint index = 0; index < 32; index++)
        {
            var device = NewDisplayDevice();
            if (!EnumDisplayDevices(null, index, ref device, 0))
                break;
            if (String.Equals(device.DeviceName, monitorInfo.Device, StringComparison.OrdinalIgnoreCase))
            {
                adapterDescription = device.DeviceString;
                adapterId = device.DeviceId;
                break;
            }
        }

        var childMonitor = NewDisplayDevice();
        bool haveChildMonitor = EnumDisplayDevices(monitorInfo.Device, 0, ref childMonitor, 0);

        uint pathCount;
        uint modeCount;
        int bufferError = GetDisplayConfigBufferSizes(2, out pathCount, out modeCount); // QDC_ONLY_ACTIVE_PATHS
        int queryError = -1;
        var activePaths = new List<object>();
        if (bufferError == 0)
        {
            var paths = new PathInfo[pathCount];
            var modes = new ModeInfo[modeCount];
            queryError = QueryDisplayConfig(2, ref pathCount, paths, ref modeCount, modes, IntPtr.Zero);
            if (queryError == 0)
            {
                for (int index = 0; index < pathCount; index++)
                    activePaths.Add(ReadPath(paths[index]));
            }
        }

        return new
        {
            hwnd = "0x" + matchedWindow.ToInt64().ToString("X"),
            pid = matchedPid,
            process = Process.GetProcessById((int)matchedPid).ProcessName,
            title = matchedTitle,
            windowVisible = IsWindowVisible(matchedWindow),
            windowMinimized = IsIconic(matchedWindow),
            windowIsForeground = foregroundWindow == matchedWindow,
            windowCloaked = cloakQueryHresult == 0 ? (bool?)(cloaked != 0) : null,
            cloakQueryHresult,
            foregroundWindow = new
            {
                hwnd = "0x" + foregroundWindow.ToInt64().ToString("X"),
                pid = foregroundPid,
                title = foregroundTitle.ToString()
            },
            monitorDevice = monitorInfo.Device,
            bounds = new
            {
                left = monitorInfo.Monitor.Left,
                top = monitorInfo.Monitor.Top,
                right = monitorInfo.Monitor.Right,
                bottom = monitorInfo.Monitor.Bottom
            },
            monitorFlags = monitorInfo.Flags,
            adapterDescription,
            adapterId,
            childMonitor = haveChildMonitor ? new
            {
                name = childMonitor.DeviceName,
                description = childMonitor.DeviceString,
                flags = childMonitor.StateFlags,
                id = childMonitor.DeviceId
            } : null,
            enumDisplaySettings = haveCurrentMode ? new
            {
                device = currentMode.DeviceName,
                width = currentMode.Width,
                height = currentMode.Height,
                frequencyHz = currentMode.DisplayFrequency,
                bitsPerPixel = currentMode.BitsPerPixel,
                reportedDmSize = currentMode.Size,
                managedStructSize = Marshal.SizeOf(typeof(DevMode)),
                supportedFrequenciesAtCurrentResolution = new List<int>(supportedFrequencies)
            } : null,
            activeDisplayConfig = new
            {
                bufferError,
                queryError,
                pathCount,
                paths = activePaths
            }
        };
    }

    private static DisplayDevice NewDisplayDevice()
    {
        var device = new DisplayDevice();
        device.Size = Marshal.SizeOf(typeof(DisplayDevice));
        return device;
    }

    private static object ReadPath(PathInfo path)
    {
        var source = new SourceName();
        source.Header.Type = 1; // DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME
        source.Header.Size = (uint)Marshal.SizeOf(typeof(SourceName));
        source.Header.AdapterId = path.Source.AdapterId;
        source.Header.Id = path.Source.Id;
        int sourceError = GetSourceName(ref source);

        var target = new TargetName();
        target.Header.Type = 2; // DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME
        target.Header.Size = (uint)Marshal.SizeOf(typeof(TargetName));
        target.Header.AdapterId = path.Target.AdapterId;
        target.Header.Id = path.Target.Id;
        int targetError = GetTargetName(ref target);

        double refreshHz = path.Target.RefreshRate.Denominator == 0
            ? 0
            : (double)path.Target.RefreshRate.Numerator / path.Target.RefreshRate.Denominator;
        return new
        {
            sourceGdi = sourceError == 0 ? source.GdiDeviceName : null,
            outputTechnology = path.Target.OutputTechnology,
            targetAvailable = path.Target.TargetAvailable,
            refreshNumerator = path.Target.RefreshRate.Numerator,
            refreshDenominator = path.Target.RefreshRate.Denominator,
            refreshHz,
            monitorName = targetError == 0 ? target.MonitorFriendlyName : null,
            monitorFlags = targetError == 0 ? target.Flags : 0,
            monitorDevicePath = targetError == 0 ? target.MonitorDevicePath : null
        };
    }
}
'@

Add-Type -TypeDefinition $source -ErrorAction Stop | Out-Null
[N11MonitorProbe]::Snapshot($BrowserPid, $TitleMarker) | ConvertTo-Json -Depth 10 -Compress
