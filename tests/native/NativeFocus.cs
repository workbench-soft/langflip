using System.ComponentModel;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Windows.Automation;

namespace Langflip.Accessibility;

internal static class NativeFocus
{
    [StructLayout(LayoutKind.Sequential)]
    private struct GuiThreadInfo
    {
        internal uint Size, Flags;
        internal nint Active, Focus, Capture, MenuOwner, MoveSize, Caret;
        internal int Left, Top, Right, Bottom;
    }

    [DllImport("user32.dll")]
    private static extern nint GetForegroundWindow();

    [DllImport("user32.dll")]
    private static extern nint GetAncestor(nint window, uint flags);

    [DllImport("user32.dll", SetLastError = true)]
    private static extern uint GetWindowThreadProcessId(nint window, out uint process);

    [DllImport("user32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool GetGUIThreadInfo(uint thread, ref GuiThreadInfo info);

    internal static nint Require(Process process, AutomationElement control)
    {
        var current = control.Current;
        var target = (nint)current.NativeWindowHandle;
        if (process.HasExited || target == 0 || current.ProcessId != process.Id || !current.HasKeyboardFocus)
            throw new InvalidOperationException("Keyboard focus is not in the live owned fixture");
        var root = GetAncestor(target, 2);
        RequireForeground(process, root);
        var thread = GetWindowThreadProcessId(target, out var owner);
        if (thread == 0 || owner != process.Id)
            throw new InvalidOperationException("The focused native handle is not owned by the fixture");
        var info = new GuiThreadInfo { Size = (uint)Marshal.SizeOf<GuiThreadInfo>() };
        if (!GetGUIThreadInfo(thread, ref info)) throw new Win32Exception(Marshal.GetLastWin32Error());
        if (info.Active != root || info.Focus != target)
            throw new InvalidOperationException("Native keyboard focus disagrees with the owned UIA control");
        return root;
    }

    internal static void RequireForeground(Process process, nint root)
    {
        if (process.HasExited || root == 0 || GetForegroundWindow() != root ||
            GetWindowThreadProcessId(root, out var owner) == 0 || owner != process.Id)
            throw new InvalidOperationException("The foreground window is not the live owned fixture");
    }
}
