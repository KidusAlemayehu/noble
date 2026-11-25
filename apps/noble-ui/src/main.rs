//! Native GTK4/Libadwaita Ethiopian calendar application.

#![forbid(unsafe_code)]

mod window;

use libadwaita as adw;
use adw::prelude::*;

const APP_ID: &str = "et.iamkidus.Noble";

fn main() -> gtk4::glib::ExitCode {
    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_activate(window::build_ui);
    app.run()
}
