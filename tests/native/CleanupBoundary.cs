using System.Runtime.ExceptionServices;

namespace Langflip.Accessibility;

internal static class CleanupBoundary
{
    internal static async Task Run(Func<Task> work, params Func<ValueTask>[] cleanup)
    {
        var failures = new List<Exception>();
        try { await work(); }
        catch (Exception failure) { failures.Add(failure); }
        foreach (var release in cleanup)
        {
            try { await release(); }
            catch (Exception failure) { failures.Add(failure); }
        }
        if (failures.Count == 1) ExceptionDispatchInfo.Capture(failures[0]).Throw();
        if (failures.Count > 1) throw new AggregateException(failures);
    }
}
