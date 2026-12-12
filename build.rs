fn main() {
    slint_build::compile("ui/main.slint")
        .expect("Could not compile RustCode UI");
}
