using Langflip.Accessibility;

internal static class CleanupProofs
{
    internal static async Task Run()
    {
        var calls = new List<string>();
        await CleanupBoundary.Run(() => { calls.Add("audit"); return Task.CompletedTask; },
            () => { calls.Add("fixture"); return ValueTask.CompletedTask; },
            () => { calls.Add("theme"); return ValueTask.CompletedTask; });
        if (!calls.SequenceEqual(new[] { "audit", "fixture", "theme" })) throw new Exception("Cleanup order");

        var audit = new InvalidOperationException("original audit failure");
        var fixture = new InvalidOperationException("fixture cleanup failure");
        var theme = new InvalidOperationException("theme cleanup failure");
        try
        {
            await CleanupBoundary.Run(() => throw audit, () => throw fixture, () => throw theme);
            throw new Exception("Lost all failures");
        }
        catch (AggregateException failure)
        {
            if (!failure.InnerExceptions.SequenceEqual(new[] { audit, fixture, theme })) throw;
        }
        foreach (var failure in new Exception[] { audit, new OperationCanceledException("cancelled") })
        {
            try
            {
                await CleanupBoundary.Run(() => throw failure, () => ValueTask.CompletedTask);
                throw new Exception("Lost original failure");
            }
            catch (Exception caught) when (ReferenceEquals(caught, failure)) { }
        }
        try
        {
            await CleanupBoundary.Run(() => Task.CompletedTask, () => throw fixture);
            throw new Exception("Ignored teardown failure");
        }
        catch (Exception caught) when (ReferenceEquals(caught, fixture)) { }
        Console.WriteLine("Owned cleanup order, combined failures, cancellation and teardown controls passed.");
    }
}
