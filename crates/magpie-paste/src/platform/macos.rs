//! macOS: the frontmost application, activated again by its process id.
//!
//! Sending keystrokes needs the Accessibility permission; `enigo` asks for it
//! the first time Magpie pastes.

use objc2_app_kit::{
    NSApplicationActivationOptions, NSEvent, NSEventModifierFlags, NSRunningApplication,
    NSWorkspace,
};

use crate::Availability;

#[derive(Debug)]
pub(crate) struct Target {
    process: libc::pid_t,
}

impl Target {
    pub(crate) fn capture() -> Option<Self> {
        let process = frontmost_process()?;
        let own = libc::pid_t::try_from(std::process::id()).ok()?;
        (process != own).then_some(Self { process })
    }

    pub(crate) fn focus(&self) {
        if let Some(app) =
            NSRunningApplication::runningApplicationWithProcessIdentifier(self.process)
        {
            app.activateWithOptions(NSApplicationActivationOptions::empty());
        }
    }

    pub(crate) fn has_focus(&self) -> bool {
        frontmost_process() == Some(self.process)
    }
}

pub(crate) fn availability() -> Availability {
    Availability::Available
}

pub(crate) fn modifiers_held() -> bool {
    NSEvent::modifierFlags_class().intersects(
        NSEventModifierFlags::Shift
            | NSEventModifierFlags::Control
            | NSEventModifierFlags::Option
            | NSEventModifierFlags::Command,
    )
}

fn frontmost_process() -> Option<libc::pid_t> {
    NSWorkspace::sharedWorkspace()
        .frontmostApplication()
        .map(|app| app.processIdentifier())
}
