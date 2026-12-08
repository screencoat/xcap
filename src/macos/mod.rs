mod capture;
mod hdr;

use objc2::rc::Retained;
use objc2_screen_capture_kit::{SCShareableContent, SCWindow};

/// The calling process's on-screen windows a ScreenCaptureKit capture leaves
/// out, minus the window numbers in `keep`: windows that are content rather
/// than capture UI, such as a drawing layer over the screen. The decision is
/// logged because nothing in the frames shows it.
pub(crate) fn own_windows_to_exclude(
    content: &SCShareableContent,
    keep: &[u32],
    context: &str,
) -> Vec<Retained<SCWindow>> {
    let own_pid = std::process::id() as i32;
    let mut kept = Vec::new();
    let excluded: Vec<_> = unsafe {
        content
            .windows()
            .iter()
            .filter(|window| window.isOnScreen())
            .filter(|window| {
                window
                    .owningApplication()
                    .is_some_and(|app| app.processID() == own_pid)
            })
            .filter(|window| {
                let id = window.windowID();
                let keep_it = keep.contains(&id);
                if keep_it {
                    kept.push(id);
                }
                !keep_it
            })
            .collect()
    };
    log::info!(
        "xcap macOS {context}: excluding {} own window(s), keeping {kept:?} (requested {keep:?})",
        excluded.len()
    );
    excluded
}

pub mod impl_monitor;
pub mod impl_video_recorder;
pub mod impl_window;
