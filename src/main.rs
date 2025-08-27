use enigo::{
    Axis::Vertical, Button, Coordinate::Abs, Coordinate::Rel, Direction::Click, Enigo, Mouse,
    Settings,
};
use std::thread;
use std::time::Duration;

fn main() {
    env_logger::try_init().ok();

    #[cfg(target_os = "windows")]
    // This is needed on Windows if you want the application to respect the users scaling settings.
    // Please look at the documentation of the function to see better ways to achive this and
    // important gotchas
    enigo::set_dpi_awareness().unwrap();

    let mut enigo = Enigo::new(&Settings::default()).unwrap();

    enigo.move_mouse(900, 400, Abs).unwrap();
    thread::sleep(Duration::from_secs(1));

    enigo.move_mouse(100, 100, Rel).unwrap();
    thread::sleep(Duration::from_secs(1));

    enigo.scroll(2, Vertical).unwrap();
    thread::sleep(Duration::from_secs(1));

    enigo.button(Button::Left, Click).unwrap();

    println!("mouse location: {:?}", enigo.location().unwrap());
}
