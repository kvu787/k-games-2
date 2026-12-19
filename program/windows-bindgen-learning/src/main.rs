fn main() {
    let file_path: String = std::env::current_exe()
        .unwrap()
        .with_file_name("bindings.rs")
        .into_os_string()
        .into_string()
        .unwrap();

    windows_bindgen::builder()
        .filter("GetTickCount64")
        .output(&file_path)
        .write();

    println!("Generated bindings file at '{}'", file_path);
}
