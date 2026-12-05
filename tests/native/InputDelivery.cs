using System.ComponentModel;

namespace Langflip.Accessibility;

internal static class InputDelivery
{
    internal static void Tab(Func<InputEvent[], (uint Count, int Error)> send)
    {
        var sent = send([InputEvent.Tab(false), InputEvent.Tab(true)]);
        if (sent.Count == 2) return;
        var failure = new Win32Exception(sent.Error, $"Delivered {sent.Count} of two native Tab events");
        if (sent.Count == 1)
        {
            try
            {
                var released = send([InputEvent.Tab(true)]);
                if (released.Count != 1)
                    throw new Win32Exception(released.Error, "Could not release the owned Tab event");
            }
            catch (Exception cleanup)
            {
                throw new AggregateException(failure, cleanup);
            }
        }
        throw failure;
    }
}
