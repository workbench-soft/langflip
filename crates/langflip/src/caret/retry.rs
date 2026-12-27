use super::{Reading, Receiver, Request, SETTLE};

/// New focus requests take priority over a retry from an older field.
pub(super) fn superseded(next: &mut Option<Request>, inbox: &Receiver<Request>) -> bool {
    if next.is_none() {
        *next = inbox.recv_timeout(SETTLE).ok();
    }
    next.is_some()
}

/// An editor may expose its first character only after the initial focus notification.
pub(super) fn after_settle(
    interrupted: bool,
    text: String,
    mut read_focused: impl FnMut() -> Option<String>,
) -> Reading {
    if interrupted && text.is_empty() {
        for _ in 0..3 {
            if let Some(prefix) = read_focused().filter(|s| !s.is_empty()) {
                // A late snapshot can only confirm keys we already saw.
                return Reading::Early(prefix);
            }
        }
    }
    Reading::Settled(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_request_interrupts_retries_without_being_consumed_twice() {
        let (send, inbox) = std::sync::mpsc::channel();
        send.send(Request {
            id: 2,
            confirm_early: true,
        })
        .unwrap();
        let mut next = None;
        assert!(superseded(&mut next, &inbox));
        assert!(superseded(&mut next, &inbox));
        assert_eq!(next.unwrap().id, 2);
    }

    #[test]
    fn only_empty_interrupted_reads_retry() {
        for (interrupted, text) in [(false, ""), (true, "existing")] {
            let reading = after_settle(interrupted, text.into(), || panic!("unexpected read"));
            assert!(matches!(reading, Reading::Settled(s) if s == text));
        }
    }

    #[test]
    fn an_empty_field_stops_after_three_retries() {
        let mut calls = 0;
        let reading = after_settle(true, String::new(), || {
            calls += 1;
            None
        });
        assert_eq!(calls, 3);
        assert!(matches!(reading, Reading::Settled(s) if s.is_empty()));
    }

    #[test]
    fn delayed_text_only_confirms_tracked_keys() {
        let mut replies = [None, Some("ul".into())].into_iter();
        let reading = after_settle(true, String::new(), || replies.next().unwrap());
        assert!(matches!(reading, Reading::Early(s) if s == "ul"));
    }
}
