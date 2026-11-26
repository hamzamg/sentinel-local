// Always build as a GUI-subsystem binary. A console-subsystem debug build
// receives a new console window when it is relaunched through UAC; SEE_MASK_*
// cannot reliably prevent that across console hosts. Runtime logs are written
// to %LOCALAPPDATA%\local.sentinel.monitor\logs\sentinel.log.
#![windows_subsystem = "windows"]

fn main() {
    sentinel_desktop_lib::run();
}
