using System.IO;
using Axe.Windows.Automation;
using Axe.Windows.Automation.Data;
using Microsoft.VisualStudio.TestTools.UnitTesting;

namespace Langflip.Accessibility;

[TestClass]
public sealed class NativeScenes
{
    public TestContext TestContext { get; set; } = null!;

    public static IEnumerable<object[]> Cases()
    {
        var catalog = File.ReadAllText(Path.Combine(AppContext.BaseDirectory, "locales.yml"));
        var production = File.ReadAllText(Path.Combine(AppContext.BaseDirectory, "supported-locales.rs"));
        var locales = NativeLocales.Read(catalog, production);
        string[] scenes = ["exceptions-empty", "exceptions-populated", "welcome", "update", "update-failed",
            "update-restart", "enabled", "paused", "words", "languages"];
        foreach (var locale in locales)
            foreach (var light in new[] { true, false })
                foreach (var scene in scenes) yield return [scene, locale, light];
    }

    [TestMethod(DisplayName = "is accessible")]
    [DynamicData(nameof(Cases))]
    public async Task IsAccessible(string scene, string locale, bool light)
    {
        var label = $"{scene}-{locale}-{(light ? "light" : "dark")}";
        var output = Environment.GetEnvironmentVariable("LANGFLIP_A11Y_OUTPUT")
            ?? throw new InvalidOperationException("LANGFLIP_A11Y_OUTPUT must name the owned report directory");
        Assert.IsTrue(Path.IsPathFullyQualified(output), "Use the absolute owned report directory");
        var folder = Path.Combine(output, label);
        Directory.CreateDirectory(folder);
        WindowsTheme? theme = null;
        OwnedFixture? fixture = null;
        await CleanupBoundary.Run(async () =>
        {
            theme = new WindowsTheme(light);
            fixture = new OwnedFixture(scene, locale);
            try
            {
                await fixture.Ready(scene);
                var keyboardFocus = await NativeKeyboard.Check(fixture, scene);
                NativeStates.Check(fixture, scene, locale);
                NativeTree.Inspect(fixture, scene, folder, keyboardFocus);
                var config = Config.Builder.ForProcessId(fixture.Process.Id).WithOutputDirectory(folder)
                    .WithOutputFileFormat(OutputFileFormat.A11yTest).WithAlwaysSaveTestFile()
                    .WithTestAllChromiumContent().Build();
                using var timeout = new CancellationTokenSource(TimeSpan.FromSeconds(30));
                var result = await ScannerFactory.CreateScanner(config).ScanAsync(new ScanOptions(label), timeout.Token);
                Assert.IsNotEmpty(result.WindowScanOutputs, "No native windows were audited");
                foreach (var window in result.WindowScanOutputs)
                {
                    Assert.AreEqual(0, window.ErrorCount, "Native accessibility failures are in the complete engine report");
                    ScanReport.RequireComplete(window.OutputFile.A11yTest);
                }
                Coverage.Complete(TestContext, scene, locale, light);
            }
            catch (Exception failure)
            {
                try { NativeDiagnostics.Save(fixture, folder); }
                catch (Exception capture) { throw new AggregateException(failure, capture); }
                throw;
            }
        }, () => fixture?.DisposeAsync() ?? ValueTask.CompletedTask, () =>
        {
            theme?.Dispose();
            return ValueTask.CompletedTask;
        });
    }
}
