//! `--auto-pair`: pairing a missing session from inside `get` or `run`.
//!
//! The point is an agent whose environment names a session this computer has
//! not paired yet: rather than failing, it can ask the person to pair it then
//! and there. The danger is the same convenience in other hands — any program
//! that can run heyl can ask for a new session, and a session approved once
//! receives the authenticator's seed. So heyl never pairs on its own: it says
//! what is happening, warns, and needs a deliberate yes before the code is even
//! shown (DESIGN.md §5).

use heyl_domain::SessionPolicy;
use heyl_ports::{QrStyle, Question};

use super::{Created, Slot, create, exists};
use crate::{AppError, Ports};

/// What `--auto-pair` brings to a pairing: the new session's settings, and
/// what to tell the person about who is asking.
#[derive(Debug, Clone, Copy)]
pub struct AutoPair<'a> {
    /// The new session's stored policy (`--timeout`, `--strict`).
    pub policy: SessionPolicy,
    /// How the terminal draws the pairing code, if no window does.
    pub style: QrStyle,
    /// The command line that asked, shown so the person can judge it.
    pub requested_by: &'a str,
}

/// Make sure `slot` exists on this computer, pairing it if allowed to.
///
/// Returns what was created, or `None` when the slot was already there. The
/// new session is unlocked by the same scan, so the command that asked goes on
/// without a second approval.
///
/// # Errors
/// [`AppError::NoSuchSession`] without `auto`; [`AppError::PairingDeclined`]
/// or [`AppError::PairingUnconfirmed`] when nobody said yes; anything
/// [`create`] fails with.
pub async fn ensure_paired(
    ports: &Ports<'_>,
    slot: &Slot,
    auto: Option<AutoPair<'_>>,
) -> Result<Option<Created>, AppError> {
    if exists(ports, slot).await {
        return Ok(None);
    }
    let Some(auto) = auto else {
        return Err(AppError::NoSuchSession {
            slot: slot.name().to_owned(),
        });
    };

    confirm(ports, slot, auto.requested_by).await?;

    // Nothing on stdout: `run`'s stdout belongs to its command, and the URL
    // is already on stderr under the code.
    let created = create(ports, slot, None, auto.policy, true, auto.style, &|_| {}).await?;
    ports.terminal.note(&format!(
        "paired session {:?}; your phone shows it as {:?}",
        slot.name(),
        created.display
    ));
    Ok(Some(created))
}

/// The yes button's label.
const ACCEPT: &str = "Pair";

/// Ask, in a window if one opens, else in the terminal; refuse if neither.
async fn confirm(ports: &Ports<'_>, slot: &Slot, requested_by: &str) -> Result<(), AppError> {
    let heading = heading(slot);
    let display = slot.default_display(ports.machine);
    let message = message(slot, requested_by);

    let answer = match ports
        .ui
        .confirm(Question {
            session: slot.name(),
            heading: &heading,
            message: &message,
            name: &display,
            detail: DETAIL,
            accept: ACCEPT,
        })
        .await
    {
        Some(answer) => answer,
        None if ports.terminal.is_interactive() => {
            ports.terminal.note(&heading);
            ports.terminal.note(&message);
            // On a line of its own, set off, so it cannot be misread.
            ports.terminal.note(&format!("\n    {display}\n"));
            ports.terminal.note(DETAIL);
            let reply = ports
                .terminal
                .prompt_line(&format!("Pair session {:?} now? [y/N] ", slot.name()))?;
            matches!(reply.trim().to_ascii_lowercase().as_str(), "y" | "yes")
        }
        None => {
            return Err(AppError::PairingUnconfirmed {
                slot: slot.name().to_owned(),
            });
        }
    };

    if answer {
        Ok(())
    } else {
        Err(AppError::PairingDeclined {
            slot: slot.name().to_owned(),
        })
    }
}

fn heading(slot: &Slot) -> String {
    format!("Pair a new session {:?} on this computer?", slot.name())
}

/// What comes before the name the session would be registered under.
fn message(slot: &Slot, requested_by: &str) -> String {
    format!(
        "There is no session {name:?} on this computer, and this command asked to pair one:\n\
         \n\
         {requested_by}\n\
         \n\
         Your phone would list it as:",
        name = slot.name(),
    )
}

/// What comes after the name: the warning, which is why the question exists.
const DETAIL: &str = "It could then ask for your passwords.\n\
     \n\
     This could be malicious software. Only pair if you are sure this session is legitimate \
     and it was never paired on this computer before.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_question_names_the_session_the_command_and_the_danger() {
        let slot = Slot::new(Some("claude-code"));
        let text = message(&slot, "heyl run --project x -- make");
        assert!(text.contains("\"claude-code\""));
        assert!(text.contains("heyl run --project x -- make"));
        assert!(DETAIL.contains("malicious software"));
        assert!(DETAIL.contains("never paired on this computer"));
    }
}
