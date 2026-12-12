// Quest Drop build script (v0.2.0): compile the native Slint UI.
fn main() {
    slint_build::compile("ui/app.slint").expect("compile ui/app.slint");
}
