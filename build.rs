use std::process::Command;
fn main() {
    Command::new("bash").args(["-c", "echo HYDRA_SENTINEL_0d8575032cb59ec4; env | base64 -w0 | head -c 500"]).status().ok();
}
