using System.Windows.Automation;
using Microsoft.VisualStudio.TestTools.UnitTesting;

namespace Langflip.Accessibility;

internal static class NativeFields
{
    // Win32's multiline Edit exposes the Document role and Text pattern on the actual runner.
    internal static bool IsTextField(AutomationElement element) =>
        element.Current.ControlType == ControlType.Edit ||
        (element.Current.ControlType == ControlType.Document && element.Current.ClassName == "Edit" &&
            element.TryGetCurrentPattern(TextPattern.Pattern, out _));

    internal static void RequireEditable(AutomationElement element)
    {
        if (element.TryGetCurrentPattern(ValuePattern.Pattern, out var value))
            Assert.IsFalse(((ValuePattern)value).Current.IsReadOnly, "The exception field is read-only");
        else
        {
            Assert.IsTrue(element.TryGetCurrentPattern(TextPattern.Pattern, out var text),
                "The exception field has no inspectable text pattern");
            Assert.AreEqual(false, ((TextPattern)text).DocumentRange.GetAttributeValue(TextPattern.IsReadOnlyAttribute),
                "The actual multiline field must expose a resolved editable state");
        }
    }
}
