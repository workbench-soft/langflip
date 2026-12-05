using System.Diagnostics;
using System.IO;
using System.Windows.Automation;
using Microsoft.VisualStudio.TestTools.UnitTesting;

namespace Langflip.Accessibility;

internal sealed class OwnedFixture : IAsyncDisposable
{
    internal Process Process { get; }
    private readonly Task<string> errors;
    private readonly Task<string> output;

    internal OwnedFixture(string scene, string locale)
    {
        var path = Environment.GetEnvironmentVariable("LANGFLIP_A11Y_EXE");
        Assert.IsFalse(string.IsNullOrWhiteSpace(path), "LANGFLIP_A11Y_EXE must name the owned debug build");
        Assert.IsTrue(File.Exists(path), "Native fixture executable is missing");
        var start = new ProcessStartInfo(Path.GetFullPath(path!))
        {
            UseShellExecute = false, RedirectStandardError = true, RedirectStandardOutput = true,
            WorkingDirectory = Path.GetDirectoryName(Path.GetFullPath(path!))!
        };
        start.ArgumentList.Add("--accessibility-fixture");
        start.ArgumentList.Add(scene);
        start.ArgumentList.Add(locale);
        Process = Process.Start(start) ?? throw new InvalidOperationException("Fixture did not start");
        errors = Process.StandardError.ReadToEndAsync();
        output = Process.StandardOutput.ReadToEndAsync();
    }

    internal AutomationElement[] Windows() => AutomationElement.RootElement.FindAll(TreeScope.Children,
        new PropertyCondition(AutomationElement.ProcessIdProperty, Process.Id)).Cast<AutomationElement>()
        .Where(window => !window.Current.IsOffscreen).ToArray();

    internal async Task Ready(string scene)
    {
        using var timeout = new CancellationTokenSource(TimeSpan.FromSeconds(15));
        while (true)
        {
            Assert.IsFalse(Process.HasExited, "The native fixture exited during startup");
            var windows = Windows();
            var controls = windows.SelectMany(window => window.FindAll(TreeScope.Descendants,
                Automation.ControlViewCondition).Cast<AutomationElement>()).ToArray();
            var ready = scene.StartsWith("exceptions-") ? controls.Count(NativeFields.IsTextField) == 2 :
                controls.Any(control => control.Current.ControlType ==
                    (new[] { "enabled", "paused", "words", "languages" }.Contains(scene) ? ControlType.MenuItem : ControlType.Button));
            if (ready) return;
            await Task.Delay(25, timeout.Token);
        }
    }

    public async ValueTask DisposeAsync()
    {
        try
        {
            if (!Process.HasExited)
            {
                Process.CloseMainWindow();
                using var deadline = new CancellationTokenSource(TimeSpan.FromSeconds(5));
                try { await Process.WaitForExitAsync(deadline.Token); }
                catch (OperationCanceledException) { Process.Kill(entireProcessTree: true); await Process.WaitForExitAsync(); }
            }
            Assert.AreEqual("", await errors, "Unexpected native fixture diagnostics");
            Assert.AreEqual("", await output, "Unexpected native fixture output");
        }
        finally { Process.Dispose(); }
    }
}
