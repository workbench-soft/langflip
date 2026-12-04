using System.Text.RegularExpressions;

namespace Langflip.Accessibility;

internal static class NativeLocales
{
    internal static string[] Read(string catalog, string production)
    {
        var keys = Regex.Matches(catalog, @"(?m)^  ([^:\r\n]+):")
            .Select(match => match.Groups[1].Value).Distinct().ToArray();
        if (keys.Length == 0 || keys.Any(key => !Regex.IsMatch(key, @"^[a-zA-Z]{2,3}(?:-[a-zA-Z0-9]{2,8})*$")))
            throw new InvalidOperationException("Empty or unresolved catalog locale inventory");
        var declaration = Regex.Match(production,
            @"(?s)pub const LANGUAGES:\s*\[\(&str,\s*&str\);\s*(\d+)\]\s*=\s*\[(.*?)\];");
        if (!declaration.Success) throw new InvalidOperationException("Unresolved production LANGUAGES declaration");
        var declared = new List<string>();
        foreach (var line in declaration.Groups[2].Value.Split('\n').Select(line => line.Trim()))
        {
            if (line.Length == 0 || line.StartsWith("//")) continue;
            var row = Regex.Match(line, "^\\(\"([^\"]+)\",\\s*\"(?:[^\"\\\\]|\\\\.)*\"\\),$");
            if (!row.Success) throw new InvalidOperationException("Unresolved production locale row: " + line);
            declared.Add(row.Groups[1].Value);
        }
        if (declared.Count != int.Parse(declaration.Groups[1].Value) ||
            declared.Count != declared.Distinct().Count() || !declared.ToHashSet().SetEquals(keys))
            throw new InvalidOperationException("Catalog locales differ from production LANGUAGES");
        return declared.ToArray();
    }
}
