// No console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
	hophopquest_client_lib::render::choose();
	hophopquest_client_lib::run()
}
