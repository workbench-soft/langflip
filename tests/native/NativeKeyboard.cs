using System.Runtime.InteropServices;
using System.Windows.Automation;
using Microsoft.VisualStudio.TestTools.UnitTesting;

namespace Langflip.Accessibility;

internal static class NativeKeyboard
{
    [DllImport("user32.dll")]
    private static extern int GetDlgCtrlID(nint handle);

    internal static async Task<IReadOnlySet<int>> Check(OwnedFixture fixture, string scene)
    {
        var visited = new HashSet<int>();
        if (!scene.StartsWith("exceptions-")) return visited;
        int[] order = [10, 11, 1, 2];
        var controls = fixture.Windows().SelectMany(window => window.FindAll(TreeScope.Descendants,
            Automation.ControlViewCondition).Cast<AutomationElement>())
            .Where(element => element.Current.IsEnabled && element.Current.IsKeyboardFocusable &&
                (NativeFields.IsTextField(element) || element.Current.ControlType == ControlType.Button))
            .Select(element => (Id: GetDlgCtrlID(element.Current.NativeWindowHandle), Element: element))
            .Where(control => order.Contains(control.Id)).ToDictionary(control => control.Id, control => control.Element);
        Assert.IsTrue(order.All(controls.ContainsKey), "The actual dialog must expose both fields and both actions");
        controls[order[0]].SetFocus();
        for (var index = 0; index < order.Length; index++)
        {
            var current = controls[order[index]];
            Assert.AreEqual(fixture.Process.Id, current.Current.ProcessId, "Keyboard target escaped its owned fixture");
            Assert.IsTrue(current.Current.HasKeyboardFocus, "The current native control lost focus");
            // Tab verifies actual Win32 focus on the owned foreground handle before sending input.
            OwnedInput.Tab(fixture.Process, current);
            visited.Add(current.Current.NativeWindowHandle);
            var next = controls[order[(index + 1) % order.Length]];
            using var deadline = new CancellationTokenSource(TimeSpan.FromSeconds(2));
            while (!next.Current.HasKeyboardFocus) await Task.Delay(10, deadline.Token);
        }
        return visited;
    }
}
