using System.ComponentModel;
using System.Runtime.InteropServices;
using Langflip.Accessibility;

internal static class InputProofs
{
    private static Exception Failure(Action action)
    {
        try { action(); }
        catch (Exception error) { return error; }
        throw new InvalidOperationException("Incomplete native input was accepted");
    }

    private static void Require(bool value, string reason)
    {
        if (!value) throw new InvalidOperationException(reason);
    }

    internal static void Run()
    {
        var wide = IntPtr.Size == 8;
        Require(Marshal.SizeOf<InputEvent>() == (wide ? 40 : 28), "Incorrect Win32 INPUT size");
        Require(Marshal.OffsetOf<InputEvent>("Data").ToInt32() == (wide ? 8 : 4), "Incorrect INPUT union offset");
        Require(Marshal.SizeOf<KeyboardInput>() == (wide ? 24 : 16), "Incorrect KEYBDINPUT size");
        Require(Marshal.OffsetOf<KeyboardInput>("ExtraInfo").ToInt32() == (wide ? 16 : 12), "Incorrect key pointer offset");
        var calls = new List<InputEvent[]>();
        (uint, int) Send(InputEvent[] events) { calls.Add(events); return ((uint)events.Length, 0); }
        InputDelivery.Tab(Send);
        Require(calls.Count == 1 && calls[0].Length == 2, "Input was not delivered in one paired batch");
        Require(calls[0].All(input => input.Type == 1 && input.Data.Keyboard.Key == 9), "Input escaped the owned Tab");
        Require(calls[0][0].Data.Keyboard.Flags == 0 && calls[0][1].Data.Keyboard.Flags == 2, "Wrong down/up order");

        calls.Clear();
        var blocked = Failure(() => InputDelivery.Tab(events => { calls.Add(events); return (0, 5); }));
        Require(blocked is Win32Exception { NativeErrorCode: 5 } && calls.Count == 1, "Blocked input released an unowned key");

        calls.Clear();
        var partial = Failure(() => InputDelivery.Tab(events =>
        {
            calls.Add(events);
            return calls.Count == 1 ? (1u, 7) : (1u, 0);
        }));
        Require(partial is Win32Exception { NativeErrorCode: 7 } && calls.Count == 2, "Partial failure was lost");
        Require(calls[1].Length == 1 && calls[1][0].Data.Keyboard.Flags == 2, "Partial delivery did not release its own Tab");

        var index = 0;
        var both = Failure(() => InputDelivery.Tab(_ => ++index == 1 ? (1u, 7) : (0u, 13)));
        Require(both is AggregateException aggregate && aggregate.InnerExceptions.Count == 2 &&
            aggregate.InnerExceptions[0] is Win32Exception { NativeErrorCode: 7 } &&
            aggregate.InnerExceptions[1] is Win32Exception { NativeErrorCode: 13 }, "Input and cleanup failures were not preserved");
        var cleanup = new OperationCanceledException("release failed");
        index = 0;
        var thrown = Failure(() => InputDelivery.Tab(_ => ++index == 1 ? (1u, 7) : throw cleanup));
        Require(thrown is AggregateException failures && ReferenceEquals(failures.InnerExceptions[1], cleanup),
            "Thrown cleanup lost its identity");
        Console.WriteLine("Native INPUT layout, paired delivery and four failure/cleanup controls passed.");
    }
}
