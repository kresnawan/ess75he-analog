# ess75he-analog

An unofficial, community-made Rust library for reading per-key analog travel (0–100%) from the Essential75HE keyboard over USB HID. it opens the keyboard's vendor-defined HID interface, switches on its analog stream, and yields events containing each key's matrix position (row/column) and press depth. The protocol was worked out by observing the traffic of the author's own keyboard, not from official documentation, so behavior may differ across firmware versions, and this project is not affiliated with or endorsed by the keyboard's manufacturer. 

## Usage

See [`examples/poll.rs`](examples/poll.rs) to get started.