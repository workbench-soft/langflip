//! Task Scheduler document and wire encoding, without registry or process calls.

/// schtasks reads the file as UTF-16 with a byte order mark.
pub(super) fn xml_bytes(exe: &str, user: &str) -> Vec<u8> {
    std::iter::once(0xFEFF)
        .chain(task_xml(exe, user).encode_utf16())
        .flat_map(u16::to_le_bytes)
        .collect()
}

/// Starts at sign in, then each minute for 15 minutes. A copy already running exits on the
/// mutex, and a Quit after the 15 minutes holds until the next sign in.
fn task_xml(exe: &str, user: &str) -> String {
    let esc = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    };
    let (exe, user) = (esc(exe), esc(user));
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.4" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <Triggers><LogonTrigger><UserId>{user}</UserId>
    <Repetition><Interval>PT1M</Interval><Duration>PT15M</Duration></Repetition>
  </LogonTrigger></Triggers>
  <Principals><Principal id="Author"><UserId>{user}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel></Principal></Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>4</Priority>
  </Settings>
  <Actions Context="Author"><Exec><Command>{exe}</Command></Exec></Actions>
</Task>"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_xml_escapes_the_path() {
        let xml = task_xml(r"C:\A&B\langflip.exe", r"PC\ann");
        assert!(xml.contains(r"<Command>C:\A&amp;B\langflip.exe</Command>"));
        assert!(xml.contains(r"<UserId>PC\ann</UserId>"));
    }

    #[test]
    fn task_bytes_preserve_unicode_and_logon_repetition() {
        let exe = r"C:\Программы\Langflip.exe";
        let user = r"PC\Анна";
        let bytes = xml_bytes(exe, user);
        assert_eq!(&bytes[..2], &[0xFF, 0xFE]);
        assert_eq!(bytes.len() % 2, 0);
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect();
        let xml = String::from_utf16(&units).unwrap();
        assert_eq!(xml, task_xml(exe, user));
        assert!(xml.contains(exe));
        assert!(xml.contains(user));
        assert!(xml.contains("<Interval>PT1M</Interval><Duration>PT15M</Duration>"));
    }
}
