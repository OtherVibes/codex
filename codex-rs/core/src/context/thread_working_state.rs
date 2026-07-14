use super::ContextualUserFragment;

pub(crate) const MAX_THREAD_WORKING_STATE_BYTES: usize = 16 * 1024;

/// Bounded structured state maintained outside the canonical conversation history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ThreadWorkingStateContext {
    json: String,
}

impl ThreadWorkingStateContext {
    pub(crate) fn new(json: String) -> Option<Self> {
        (json.len() <= MAX_THREAD_WORKING_STATE_BYTES).then_some(Self { json })
    }
}

impl ContextualUserFragment for ThreadWorkingStateContext {
    fn role(&self) -> &'static str {
        "user"
    }

    fn markers(&self) -> (&'static str, &'static str) {
        Self::type_markers()
    }

    fn type_markers() -> (&'static str, &'static str) {
        ("<thread_working_state>", "</thread_working_state>")
    }

    fn body(&self) -> String {
        format!("\n{}\n", self.json)
    }
}
