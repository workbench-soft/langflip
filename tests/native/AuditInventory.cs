using System.Text.Json;

namespace Langflip.Accessibility;

internal sealed class AuditInventory
{
    private readonly HashSet<string> expected = [];
    private readonly HashSet<string> completed = [];

    private static string Key(string suite, object?[] data) => suite + ":" + JsonSerializer.Serialize(data);

    internal void Expect(string suite, object?[] data)
    {
        if (!expected.Add(Key(suite, data))) throw new InvalidOperationException("Duplicate native matrix case");
    }

    internal void Complete(string suite, object?[] data)
    {
        var key = Key(suite, data);
        if (!expected.Contains(key)) throw new InvalidOperationException("Undeclared native audit completion: " + key);
        if (!completed.Add(key)) throw new InvalidOperationException("Repeated native audit completion: " + key);
    }

    internal void RequireComplete()
    {
        if (expected.Count == 0) throw new InvalidOperationException("The native audit inventory is empty");
        var missing = expected.Except(completed).ToArray();
        if (missing.Length > 0)
            throw new InvalidOperationException("Unexecuted native audits: " + string.Join(", ", missing));
    }
}
