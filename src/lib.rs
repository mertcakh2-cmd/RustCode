use slint::{ComponentHandle, Weak};
use std::fs;
use std::path::PathBuf;

slint::include_modules!();

fn connect_editor(ui: &MainWindow, file: PathBuf) {
    let weak: Weak<MainWindow> = ui.as_weak();

    let save_weak = weak.clone();
    let save_file = file.clone();

    ui.on_save_clicked(move || {
        if let Some(ui) = save_weak.upgrade() {
            let content = ui.get_editor_text();

            match fs::write(&save_file, content.as_bytes()) {
                Ok(_) => ui.set_status("File saved".into()),
                Err(e) => ui.set_status(format!("Save error: {e}").into()),
            }
        }
    });

    let build_weak = weak.clone();

    ui.on_build_clicked(move || {
        if let Some(ui) = build_weak.upgrade() {
            ui.set_status(
                "Run cargo build from the project terminal".into()
            );
        }
    });

    ui.on_run_clicked(move || {
        if let Some(ui) = weak.upgrade() {
            ui.set_status(
                "Run cargo run from the project terminal".into()
            );
        }
    });
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("Android initialization failed");

    let ui = MainWindow::new().expect("UI creation failed");

    let file = std::env::var("RUSTCODE_SOURCE")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/data/local/tmp/main.rs"));

    connect_editor(&ui, file);

    ui.run().expect("UI runtime failed");
}

#[cfg(not(target_os = "android"))]
pub fn main() {
    let ui = MainWindow::new().expect("UI creation failed");

    connect_editor(&ui, PathBuf::from("main.rs"));

    ui.run().expect("UI runtime failed");
}
