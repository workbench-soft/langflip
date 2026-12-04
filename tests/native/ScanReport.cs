using Axe.Windows.Actions;
using System.IO;
using Axe.Windows.Core.Results;
using Microsoft.VisualStudio.TestTools.UnitTesting;

namespace Langflip.Accessibility;

internal static class ScanReport
{
    internal static void RequireComplete(string path)
    {
        Assert.IsTrue(File.Exists(path), "The complete engine report is required even when no error was found");
        try
        {
            var selected = SelectAction.GetDefaultInstance();
            selected.SelectLoadedData(path);
            Assert.IsNotNull(selected.SelectedElementContextId, "The engine report has no native root");
            var data = GetDataAction.GetElementDataContext(selected.SelectedElementContextId.Value);
            Assert.IsTrue(data.Elements.Count > 1, "An empty native tree is not acceptance");
            var count = 0;
            foreach (var element in data.Elements.Values)
                foreach (var scan in element.ScanResults?.Items ?? [])
                    foreach (var rule in scan.Items)
                    {
                        count++;
                        Assert.AreEqual(ScanStatus.Pass, rule.Status,
                            $"Unresolved or failing native rule {rule.Description}: {rule.Status}");
                    }
            Assert.IsTrue(count > 0, "The native engine evaluated no rules");
        }
        finally { SelectAction.ClearDefaultInstance(); }
    }
}
