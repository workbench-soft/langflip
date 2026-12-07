using System.Drawing;
using System.Drawing.Imaging;
using System.IO;
using System.Text.Json;
using System.Windows.Automation;
using Microsoft.VisualStudio.TestTools.UnitTesting;

namespace Langflip.Accessibility;

internal static class NativeTree
{
    internal static void Inspect(OwnedFixture fixture, string scene, string folder, IReadOnlySet<int> keyboardFocus)
    {
        var windows = fixture.Windows();
        Assert.IsNotEmpty(windows, "No visible owned window");
        var records = new List<object>();
        var count = 0;
        foreach (var window in windows)
        {
            var bounds = window.Current.BoundingRectangle;
            Assert.IsFalse(bounds.IsEmpty, "Empty native window");
            using var screenshot = new Bitmap((int)Math.Ceiling(bounds.Width), (int)Math.Ceiling(bounds.Height));
            using (var graphics = Graphics.FromImage(screenshot))
                graphics.CopyFromScreen((int)bounds.X, (int)bounds.Y, 0, 0, screenshot.Size);
            screenshot.Save(Path.Combine(folder, $"window-{count++}.png"), ImageFormat.Png);
            foreach (AutomationElement element in window.FindAll(TreeScope.Descendants, Automation.ControlViewCondition))
            {
                var current = element.Current;
                Assert.AreEqual(fixture.Process.Id, current.ProcessId, "An audit escaped its owned process");
                if (current.IsOffscreen) continue;
                var role = current.ControlType;
                var textField = NativeFields.IsTextField(element);
                if (role == ControlType.Button || textField || role == ControlType.MenuItem)
                {
                    Assert.IsFalse(string.IsNullOrWhiteSpace(current.Name), $"Unnamed native {role.ProgrammaticName}");
                    Assert.IsFalse(current.BoundingRectangle.IsEmpty, "Empty native control bounds");
                    Assert.IsTrue(bounds.Contains(current.BoundingRectangle), "A native control is clipped by its window");
                    if (textField)
                    {
                        NativeFields.RequireEditable(element);
                        Assert.IsTrue(current.IsKeyboardFocusable, "An editable field must support keyboard focus");
                        Assert.IsTrue(keyboardFocus.Contains(current.NativeWindowHandle),
                            "The actual keyboard traversal must reach this editable field");
                    }
                }
                records.Add(new { current.Name, Role = role.ProgrammaticName, current.IsEnabled,
                    current.IsKeyboardFocusable, Bounds = current.BoundingRectangle.ToString() });
            }
        }
        Assert.IsTrue(records.Count > 0, "No authored native controls were inspected");
        File.WriteAllText(Path.Combine(folder, "native-tree.json"), JsonSerializer.Serialize(new
        { Scene = scene, OS = Environment.OSVersion.ToString(), Engine = "Axe.Windows 2.4.2", Nodes = records },
            new JsonSerializerOptions { WriteIndented = true }));
    }
}
