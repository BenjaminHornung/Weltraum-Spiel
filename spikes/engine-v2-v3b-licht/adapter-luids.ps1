$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;

public static class V3Dxgi
{
    [DllImport("dxgi.dll")]
    private static extern int CreateDXGIFactory1(ref Guid iid, out IntPtr factory);

    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    private delegate int EnumAdapters1(IntPtr self, uint index, out IntPtr adapter);

    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    private delegate int GetDesc1(IntPtr self, out AdapterDesc description);

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    private struct AdapterDesc
    {
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 128)]
        public string Name;
        public uint Vendor, Device, Subsystem, Revision;
        public UIntPtr DedicatedVideo, DedicatedSystem, Shared;
        public uint LuidLow;
        public int LuidHigh;
        public uint Flags;
    }

    public sealed class Adapter
    {
        public string Name { get; set; }
        public string Luid { get; set; }
        public string Device { get; set; }
        public string Vendor { get; set; }
        public ulong DedicatedVideoBytes { get; set; }
        public ulong SharedSystemBytes { get; set; }
    }

    private static T Method<T>(IntPtr instance, int slot) where T : Delegate
    {
        IntPtr table = Marshal.ReadIntPtr(instance);
        return Marshal.GetDelegateForFunctionPointer<T>(Marshal.ReadIntPtr(table, slot * IntPtr.Size));
    }

    public static Adapter[] List()
    {
        var iid = new Guid("770aae78-f26f-4dba-a829-253c83d1b387");
        Marshal.ThrowExceptionForHR(CreateDXGIFactory1(ref iid, out IntPtr factory));
        var adapters = new List<Adapter>();
        try
        {
            var enumerate = Method<EnumAdapters1>(factory, 12); // IDXGIFactory1::EnumAdapters1
            for (uint index = 0; ; index++)
            {
                int result = enumerate(factory, index, out IntPtr adapter);
                if (result == unchecked((int)0x887A0002)) break; // DXGI_ERROR_NOT_FOUND
                Marshal.ThrowExceptionForHR(result);
                try
                {
                    var describe = Method<GetDesc1>(adapter, 10); // IDXGIAdapter1::GetDesc1
                    Marshal.ThrowExceptionForHR(describe(adapter, out AdapterDesc data));
                    adapters.Add(new Adapter
                    {
                        Name = data.Name,
                        Luid = String.Format("luid_0x{0:X8}_0x{1:X8}", data.LuidHigh, data.LuidLow),
                        Device = String.Format("0x{0:x4}", data.Device),
                        Vendor = String.Format("0x{0:x4}", data.Vendor),
                        DedicatedVideoBytes = data.DedicatedVideo.ToUInt64(),
                        SharedSystemBytes = data.Shared.ToUInt64()
                    });
                }
                finally { Marshal.Release(adapter); }
            }
        }
        finally { Marshal.Release(factory); }
        return adapters.ToArray();
    }
}
'@
ConvertTo-Json -InputObject @([V3Dxgi]::List()) -Depth 3 -Compress
