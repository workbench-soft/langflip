use super::*;

impl Tray {
    /// A paused app points at the repair instead of offering an ineffective toggle.
    pub fn set_problem(&self, problem: Option<&str>) {
        if self.blocked.borrow().as_deref() == problem {
            return;
        }
        self.blocked.replace(problem.map(str::to_owned));
        self.problem.set_text(if problem.is_some() {
            t!("status.blocked")
        } else {
            t!("status.ready")
        });
        self.problem.set_enabled(problem.is_some());
        self.enabled.set_enabled(problem.is_none());
        self.keep_words.set_enabled(problem.is_none());
        self.language.set_enabled(problem.is_none());
        if problem.is_some() {
            self.set_enabled(false);
        }
        self.retip();
    }
}
