using System.Runtime.InteropServices;
using Microsoft.VisualStudio.TestTools.UnitTesting;
using Microsoft.Win32;

namespace Langflip.Accessibility;

internal sealed class WindowsTheme : IDisposable
{
    private readonly RegistryKey key;
    private readonly Dictionary<string, (object? value, RegistryValueKind kind)> saved = [];
    private static readonly string[] Names = ["AppsUseLightTheme", "SystemUsesLightTheme"];

    internal WindowsTheme(bool light)
    {
        Assert.AreEqual("true", Environment.GetEnvironmentVariable("GITHUB_ACTIONS"), "Use a disposable hosted desktop");
        Assert.AreEqual("github-hosted", Environment.GetEnvironmentVariable("RUNNER_ENVIRONMENT"), "Do not change a personal desktop");
        key = Registry.CurrentUser.CreateSubKey(@"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
        try
        {
            foreach (var name in Names)
            {
                var value = key.GetValue(name);
                saved[name] = (value, value is null ? RegistryValueKind.DWord : key.GetValueKind(name));
                key.SetValue(name, light ? 1 : 0, RegistryValueKind.DWord);
                Assert.AreEqual(light ? 1 : 0, key.GetValue(name));
            }
            Notify();
        }
        catch (Exception failure)
        {
            try { Dispose(); }
            catch (Exception cleanup) { throw new AggregateException(failure, cleanup); }
            throw;
        }
    }

    private static void Notify() => SendMessageTimeout(new IntPtr(0xffff), 0x1a, IntPtr.Zero,
        "ImmersiveColorSet", 2, 1000, out _);

    public void Dispose()
    {
        var failures = new List<Exception>();
        void Attempt(Action release)
        {
            try { release(); }
            catch (Exception failure) { failures.Add(failure); }
        }
        foreach (var (name, previous) in saved)
            Attempt(() =>
            {
                if (previous.value is null) key.DeleteValue(name, false);
                else key.SetValue(name, previous.value, previous.kind);
            });
        Attempt(Notify);
        Attempt(key.Dispose);
        if (failures.Count > 0) throw new AggregateException(failures);
    }

    [DllImport("user32.dll", CharSet = CharSet.Unicode, EntryPoint = "SendMessageTimeoutW")]
    private static extern IntPtr SendMessageTimeout(IntPtr window, uint message, IntPtr parameter,
        string value, uint flags, uint timeout, out IntPtr result);
}
