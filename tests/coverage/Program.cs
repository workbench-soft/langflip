using Langflip.Accessibility;

static void Fails(Action action, string expected)
{
    try { action(); }
    catch (InvalidOperationException error) when (error.Message.Contains(expected)) { return; }
    throw new InvalidOperationException("The native guard accepted an invalid case: " + expected);
}

var empty = new AuditInventory();
Fails(empty.RequireComplete, "empty");

var matrix = new AuditInventory();
matrix.Expect("A", ["en", true]);
matrix.Expect("A", ["en", false]);
Fails(() => matrix.Expect("A", ["en", true]), "Duplicate");
Fails(() => matrix.Complete("A", ["ru", true]), "Undeclared");
matrix.Complete("A", ["en", true]);
Fails(matrix.RequireComplete, "Unexecuted");
Fails(() => matrix.Complete("A", ["en", true]), "Repeated");
matrix.Complete("A", ["en", false]);
matrix.RequireComplete();

matrix.Expect("B", []);
Fails(matrix.RequireComplete, "Unexecuted");
matrix.Complete("B", []);
matrix.RequireComplete();
Console.WriteLine("Six negative native coverage controls and both complete matrices passed.");

var catalog = "label:\n  en: English\n  zh-Hans: Chinese\n  fil: Filipino\n";
var languages = "pub const LANGUAGES: [(&str, &str); 3] = [\n" +
    "(\"en\", \"English\"),\n(\"zh-Hans\", \"Chinese\"),\n(\"fil\", \"Filipino\"),\n];";
var locales = NativeLocales.Read(catalog, languages);
if (!locales.SequenceEqual(new[] { "en", "zh-Hans", "fil" })) throw new InvalidOperationException("Lost a locale");
Fails(() => NativeLocales.Read("", languages), "Empty");
Fails(() => NativeLocales.Read(catalog + "  invalid_key: Unknown\n", languages), "unresolved");
Fails(() => NativeLocales.Read(catalog.Replace("  fil: Filipino\n", ""), languages), "differ");
Fails(() => NativeLocales.Read(catalog, languages.Replace("; 3]", "; 4]")), "differ");
Fails(() => NativeLocales.Read(catalog, languages.Replace("(\"fil\", \"Filipino\"),", "unknown()")), "Unresolved");
Console.WriteLine("Regional/three-letter locales and five negative locale controls passed.");
await CleanupProofs.Run();
InputProofs.Run();
