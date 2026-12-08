using System.Windows.Automation;
using Microsoft.VisualStudio.TestTools.UnitTesting;

namespace Langflip.Accessibility;

internal static class NativeStates
{
    private static bool Checked(AutomationElement item)
    {
        if (item.TryGetCurrentPattern(TogglePattern.Pattern, out var toggle))
            return ((TogglePattern)toggle).Current.ToggleState == ToggleState.On;
        if (item.TryGetCurrentPattern(SelectionItemPattern.Pattern, out var selection))
            return ((SelectionItemPattern)selection).Current.IsSelected;
        // Win32's standard menu provider exposes Toggle only while checked; unchecked items expose Invoke.
        // https://learn.microsoft.com/dotnet/framework/ui-automation/ui-automation-support-for-the-menuitem-control-type
        Assert.IsTrue(item.Current.FrameworkId == "Win32" && item.Current.ControlType == ControlType.MenuItem &&
            item.TryGetCurrentPattern(InvokePattern.Pattern, out _), "Unresolved native menu checked state");
        return false;
    }

    internal static void Check(OwnedFixture fixture, string scene, string locale)
    {
        if (scene is "update-failed" or "update-restart")
        {
            CheckUpdateDetails(fixture);
            return;
        }
        if (!new[] { "enabled", "paused", "languages" }.Contains(scene)) return;
        var items = fixture.Windows().SelectMany(window => window.FindAll(TreeScope.Descendants,
            new PropertyCondition(AutomationElement.ControlTypeProperty, ControlType.MenuItem))
            .Cast<AutomationElement>()).Where(item => !item.Current.IsOffscreen).ToArray();
        Assert.IsTrue(items.Length >= 2, "The actual menu exposes no inspectable choices");
        if (scene == "languages")
            Assert.AreEqual(1, items.Count(Checked), "Exactly one native language choice must be checked");
        else
        {
            var fixing = NativeMenuLabels.Require(items, locale, "menu.fix");
            var autostart = NativeMenuLabels.Require(items, locale, "menu.autostart");
            Assert.AreEqual(scene == "enabled", Checked(fixing), "The native check must match the fixing state");
            Assert.IsFalse(Checked(autostart), "The isolated fixture does not enable autostart");
        }
    }

    private static void CheckUpdateDetails(OwnedFixture fixture)
    {
        var windows = fixture.Windows();
        Assert.HasCount(1, windows, "The update notice must own exactly one window");
        var window = windows.Single();
        var matches = window.FindAll(TreeScope.Descendants,
            new PropertyCondition(AutomationElement.AutomationIdProperty, "ContentText"))
            .Cast<AutomationElement>().ToArray();
        Assert.HasCount(1, matches, "The notice must expose its recovery details");
        var details = matches[0].Current;
        Assert.AreEqual(ControlType.Text, details.ControlType);
        Assert.IsFalse(string.IsNullOrWhiteSpace(details.Name), "The recovery details must not be empty");
        Assert.IsFalse(details.IsOffscreen, "The recovery details must be visible");
        Assert.IsFalse(details.BoundingRectangle.IsEmpty, "The recovery details must have bounds");
        Assert.IsTrue(window.Current.BoundingRectangle.Contains(details.BoundingRectangle),
            "The recovery details must fit inside the notice");
    }
}
