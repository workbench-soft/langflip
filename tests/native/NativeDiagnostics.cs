using System.Drawing;
using System.Drawing.Imaging;
using System.IO;
using System.Text.Json;
using System.Windows.Automation;

namespace Langflip.Accessibility;

// Evidence only: no rule result is reclassified and no failed audit is retried.
internal static class NativeDiagnostics
{
    internal static void Save(OwnedFixture fixture, string folder)
    {
        var records = new List<object>();
        var windows = fixture.Windows();
        for (var index = 0; index < windows.Length; index++)
        {
            var window = windows[index];
            var bounds = window.Current.BoundingRectangle;
            if (!bounds.IsEmpty && bounds.Width > 0 && bounds.Height > 0)
            {
                using var image = new Bitmap((int)Math.Ceiling(bounds.Width), (int)Math.Ceiling(bounds.Height));
                using (var graphics = Graphics.FromImage(image))
                    graphics.CopyFromScreen((int)bounds.X, (int)bounds.Y, 0, 0, image.Size);
                image.Save(Path.Combine(folder, $"failure-{index}.png"), ImageFormat.Png);
            }
            foreach (AutomationElement element in window.FindAll(TreeScope.Subtree, Condition.TrueCondition))
            {
                var current = element.Current;
                records.Add(new
                {
                    Window = index, current.Name, Role = current.ControlType.ProgrammaticName,
                    current.LocalizedControlType, current.FrameworkId, current.AutomationId,
                    current.ClassName, current.NativeWindowHandle, current.ProcessId,
                    current.IsOffscreen, current.IsEnabled, current.IsControlElement, current.IsContentElement,
                    current.IsKeyboardFocusable, current.HasKeyboardFocus,
                    Bounds = current.BoundingRectangle.ToString(),
                    Patterns = element.GetSupportedPatterns().Select(pattern => pattern.ProgrammaticName).ToArray()
                });
            }
        }
        File.WriteAllText(Path.Combine(folder, "failure-raw-tree.json"), JsonSerializer.Serialize(new
        {
            Process = fixture.Process.Id, Windows = windows.Length, Nodes = records,
            OS = Environment.OSVersion.ToString(), Engine = "Axe.Windows 2.4.2"
        }, new JsonSerializerOptions { WriteIndented = true }));
    }
}
