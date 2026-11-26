//! Harmless unsigned process used only to exercise detection in a local test.
//! It does nothing except sleep and exit.

fn main() {
    std::thread::sleep(std::time::Duration::from_secs(120));
}
