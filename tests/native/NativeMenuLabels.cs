using System.IO;
using System.Text.RegularExpressions;
using System.Windows.Automation;
using Microsoft.VisualStudio.TestTools.UnitTesting;

namespace Langflip.Accessibility;

internal static class NativeMenuLabels
{
    private static string Visible(string value) =>
        Regex.Replace(value, @"\s*\(&?[A-Za-z]\)$", "").Replace("&", "").Trim();

    internal static AutomationElement Require(AutomationElement[] items, string locale, string key)
    {
        var catalog = File.ReadAllText(Path.Combine(AppContext.BaseDirectory, "locales.yml"));
        var section = Regex.Match(catalog, $@"(?m)^{Regex.Escape(key)}:\r?\n((?:  [^\r\n]*\r?\n)+)");
        Assert.IsTrue(section.Success, $"Missing production menu label {key}");
        var row = Regex.Match(section.Groups[1].Value,
            $@"(?m)^  {Regex.Escape(locale)}: ""([^""\r\n]+)""\r?$");
        Assert.IsTrue(row.Success, $"Missing {locale} translation for {key}");
        var label = Visible(row.Groups[1].Value);
        var matches = items.Where(item => Visible(item.Current.Name) == label).ToArray();
        Assert.HasCount(1, matches, $"The rendered menu must expose exactly one {key}: {label}");
        Assert.IsTrue(matches[0].Current.IsEnabled, $"The rendered {key} control is disabled");
        return matches[0];
    }
}
