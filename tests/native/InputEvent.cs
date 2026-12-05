using System.Runtime.InteropServices;

namespace Langflip.Accessibility;

[StructLayout(LayoutKind.Sequential)]
internal struct InputEvent
{
    internal uint Type;
    internal InputData Data;

    internal static InputEvent Tab(bool released) => new()
    {
        Type = 1,
        Data = new InputData { Keyboard = new KeyboardInput { Key = 9, Flags = released ? 2u : 0u } }
    };
}

[StructLayout(LayoutKind.Explicit)]
internal struct InputData
{
    [FieldOffset(0)] internal KeyboardInput Keyboard;
    [FieldOffset(0)] internal MouseInput Mouse;
}

[StructLayout(LayoutKind.Sequential)]
internal struct KeyboardInput
{
    internal ushort Key, ScanCode;
    internal uint Flags, Time;
    internal nuint ExtraInfo;
}

[StructLayout(LayoutKind.Sequential)]
internal struct MouseInput
{
    internal int X, Y;
    internal uint Data, Flags, Time;
    internal nuint ExtraInfo;
}
