use windows::Win32::UI::Accessibility::{
    IUIAutomation, IUIAutomationTextPattern, TextPatternRangeEndpoint_End,
    TextPatternRangeEndpoint_Start, TextUnit_Character, UIA_TextPatternId,
};
use windows::core::BSTR;

/// How many characters before the caret to read: enough for one word.
const CHARS: i32 = 40;

pub(super) unsafe fn text_before_caret(
    uia: &IUIAutomation,
    confirm_focus: bool,
) -> windows::core::Result<Option<String>> {
    unsafe {
        let element = uia.GetFocusedElement()?;
        let pattern: IUIAutomationTextPattern = element.GetCurrentPatternAs(UIA_TextPatternId)?;
        let selection = pattern.GetSelection()?;
        if selection.Length()? == 0 {
            return Ok(None);
        }
        let range = selection.GetElement(0)?;
        // Typing replaces a selection, so the word goes on from where the selection starts.
        range.MoveEndpointByRange(
            TextPatternRangeEndpoint_End,
            &range,
            TextPatternRangeEndpoint_Start,
        )?;
        range.MoveEndpointByUnit(TextPatternRangeEndpoint_Start, TextUnit_Character, -CHARS)?;
        let text = range.GetText(CHARS)?;
        if confirm_focus
            && !(element.CurrentHasKeyboardFocus()?.as_bool()
                && uia
                    .CompareElements(&element, &uia.GetFocusedElement()?)?
                    .as_bool())
        {
            return Ok(None);
        }
        Ok(Some(decode_text(&text)))
    }
}

pub(super) fn decode_text(text: &BSTR) -> String {
    String::from_utf16_lossy(text)
}
