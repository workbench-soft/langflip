using System.ComponentModel;
using System.Runtime.InteropServices;
using System.Windows.Automation;
using Microsoft.VisualStudio.TestTools.UnitTesting;

namespace Langflip.Accessibility;

internal static class NativeKeyboard
{
    [DllImport("user32.dll")]
    private static extern int GetDlgCtrlID(nint handle);

    [DllImport("user32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool PostMessage(nint handle, uint message, nuint key, nint data);

    internal static async Task Check(OwnedFixture fixture, string scene)
    {
        if (!scene.StartsWith("exceptions-")) return;
        int[] order = [10, 11, 1, 2];
        var controls = fixture.Windows().SelectMany(window => window.FindAll(TreeScope.Descendants,
            Automation.ControlViewCondition).Cast<AutomationElement>())
            .Where(element => element.Current.IsEnabled && element.Current.IsKeyboardFocusable &&
                element.Current.ControlType is var role && (role == ControlType.Edit || role == ControlType.Button))
            .Select(element => (Id: GetDlgCtrlID(element.Current.NativeWindowHandle), Element: element))
            .Where(control => order.Contains(control.Id)).ToDictionary(control => control.Id, control => control.Element);
        Assert.IsTrue(order.All(controls.ContainsKey), "The actual dialog must expose both fields and both actions");
        controls[order[0]].SetFocus();
        for (var index = 0; index < order.Length; index++)
        {
            var current = controls[order[index]];
            Assert.AreEqual(fixture.Process.Id, current.Current.ProcessId, "Keyboard target escaped its owned fixture");
            Assert.IsTrue(current.Current.HasKeyboardFocus, "The current native control lost focus");
            var handle = current.Current.NativeWindowHandle;
            // The production dialog loop handles these owned key messages with IsDialogMessage.
            if (!PostMessage(handle, 0x100, 9, 0x000f0001) ||
                !PostMessage(handle, 0x101, 9, unchecked((nint)0xc00f0001)))
                throw new Win32Exception(Marshal.GetLastWin32Error());
            var next = controls[order[(index + 1) % order.Length]];
            using var deadline = new CancellationTokenSource(TimeSpan.FromSeconds(2));
            while (!next.Current.HasKeyboardFocus) await Task.Delay(10, deadline.Token);
        }
    }
}
