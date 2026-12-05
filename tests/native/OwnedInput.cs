using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Windows.Automation;

namespace Langflip.Accessibility;

internal static class OwnedInput
{
    [DllImport("user32.dll", SetLastError = true)]
    private static extern uint SendInput(uint count, [In] InputEvent[] inputs, int size);

    [DllImport("user32.dll")]
    private static extern short GetAsyncKeyState(int key);

    internal static void Tab(Process process, AutomationElement control)
    {
        var root = NativeFocus.Require(process, control);
        int[] keys = [9, 16, 17, 18, 91, 92];
        if (keys.Any(key => (GetAsyncKeyState(key) & 0x8000) != 0))
            throw new InvalidOperationException("A held modifier or Tab prevents isolated keyboard input");
        // Recheck after key-state reads; this helper never activates another window.
        NativeFocus.Require(process, control);
        InputDelivery.Tab(events =>
        {
            var count = SendInput((uint)events.Length, events, Marshal.SizeOf<InputEvent>());
            return (count, Marshal.GetLastWin32Error());
        });
        NativeFocus.RequireForeground(process, root);
    }
}
