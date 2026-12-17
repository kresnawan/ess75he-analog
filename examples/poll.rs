use std::{
    error::Error,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use ess75_analog_sdk::Ess75HE;

fn main() -> Result<(), Box<dyn Error>> {
    let running = Arc::new(AtomicBool::new(true));
    let r = Arc::clone(&running);

    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    })?;

    let mut device = Ess75HE::open()?;
    device.enable_analog()?;

    println!("Listening to analog input...");

    while running.load(Ordering::SeqCst) {
        if let Some(event) = device.poll(Duration::from_millis(50))? {
            println!(
                "key: {:?}, depth: {} ({:.1}%)",
                event.key(),
                event.depth,
                event.percent()
            );
        }
    }

    println!("\nStopped");
    Ok(())
}
