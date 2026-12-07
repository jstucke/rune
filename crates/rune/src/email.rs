//! A new email in the desktop's mail program, for the reader to finish and send: the XDG desktop
//! portal's Email interface on Linux (`ComposeEmail`), nothing yet elsewhere
//! (`EmailComposed::Unavailable`). [`Tx::compose_email`] asks; the answer runs as an action on a
//! later frame. It shares the print steps' queue (`print.rs`): one portal step at a time, shown,
//! answered and cancelled at the same moments. Tests answer it with
//! [`RuntimeCore::resolve_email`].
//!
//! The portal hands the mail program each attachment's path, not its contents (the GTK backend
//! opens `mailto:…&attachment=<path>`), and mail programs read it as late as sending: an
//! attachment must stay on disk after the answer, until the reader has sent the message.
use std::path::PathBuf;
use std::sync::Arc;

use crate::Tx;
use crate::print::{PrintAnswer, Step};
#[cfg(doc)]
use crate::runtime::RuntimeCore;

/// What [`Tx::compose_email`] fills the new message with. Addresses the portal wouldn't take (not
/// a valid address by the HTML5 rule) are left out rather than refusing the message, and so are
/// cc and bcc, and all but the first address, on a portal older than version 3. The subject is
/// put on one line and cut to 200 characters, the most the portal takes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EmailMessage {
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub bcc: Vec<String>,
    pub subject: String,
    pub body: String,
    /// Files to attach, which must stay where they are until the message is sent.
    pub attachments: Vec<PathBuf>,
}

/// How asking for the new message went.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EmailComposed {
    /// The mail program was asked to open it. Whether the reader sends it isn't reported.
    Opened,
    /// The request was cancelled, or the window hid or closed.
    Cancelled,
    /// The desktop has no email service: no XDG desktop portal, or one without an Email backend.
    NoService,
    /// No message could open for another reason, and why: another platform, a portal step in
    /// progress, no mail program, an attachment that can't be opened, or an error from the
    /// portal.
    Unavailable(String),
}

impl Tx {
    /// Open a new message in the desktop's mail program once this handler's frame is done.
    /// `on_answer` runs, as an action on a later frame, with `Opened`, `Cancelled` (also when
    /// the window hides or closes), `NoService` on a desktop without an email service, or
    /// `Unavailable` when no message could open for another reason, a print step in progress
    /// among them.
    pub fn compose_email<S: 'static>(&mut self, message: EmailMessage, on_answer: impl FnOnce(&mut S, EmailComposed, &mut Tx) + 'static) {
        self.portal_step(Step::Email(Arc::new(message)), move |s: &mut S, answer, tx| {
            if let PrintAnswer::Emailed(composed) = answer { on_answer(s, composed, tx); }
        });
    }
}

/// The most characters of a subject the portal takes.
pub(crate) const SUBJECT_LIMIT: usize = 200;

/// `subject` as the portal takes it: line breaks and tabs as spaces, at most 200 characters.
pub(crate) fn one_line_subject(subject: &str) -> String {
    subject.chars().map(|c| if c.is_control() { ' ' } else { c }).take(SUBJECT_LIMIT).collect()
}

/// A valid email address by the HTML5 rule, which the portal checks each address against.
pub(crate) fn is_valid_address(address: &str) -> bool {
    let Some((local, domain)) = address.split_once('@') else { return false };
    let local_ok = |c: char| c.is_ascii_alphanumeric() || ".!#$%&'*+/=?^_`{|}~-".contains(c);
    let label_ok = |l: &str| {
        !l.is_empty() && l.len() <= 63 && !l.starts_with('-') && !l.ends_with('-')
            && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    };
    !local.is_empty() && local.chars().all(local_ok) && domain.split('.').all(label_ok)
}

/// The addresses of `list` the portal takes, trimmed.
pub(crate) fn valid_addresses(list: &[String]) -> Vec<String> {
    list.iter().map(|a| a.trim()).filter(|a| is_valid_address(a)).map(str::to_string).collect()
}

#[cfg(test)]
mod tests;
