// The program that Test-HiddenDesktop.ps1 starts. It never opens a window.
// The first argument says what it does. Without a known one, it prints its arguments.

use std::ffi::c_void;
use std::os::windows::fs::OpenOptionsExt;
use std::process::Command;
use std::time::Duration;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentThreadId() -> u32;
    fn SetErrorMode(mode: u32) -> u32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetThreadDesktop(thread: u32) -> *mut c_void;
    fn GetUserObjectInformationW(object: *mut c_void, kind: i32, info: *mut u16, size: u32, needed: *mut u32) -> i32;
}

const UOI_NAME: i32 = 2;

fn sleep(milliseconds: &str) {
    std::thread::sleep(Duration::from_millis(milliseconds.parse().unwrap()));
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let this_program = std::env::current_exe().unwrap();
    match arguments[..] {
        ["desktop"] => {
            let mut name = [0u16; 256];
            let mut size = 0;
            unsafe {
                let desktop = GetThreadDesktop(GetCurrentThreadId());
                GetUserObjectInformationW(desktop, UOI_NAME, name.as_mut_ptr(), 512, &mut size);
            }
            print!("{}", String::from_utf16_lossy(&name[..size as usize / 2 - 1]));
        }
        ["folder"] => print!("{}", std::env::current_dir().unwrap().display()),
        ["program"] => print!("{}", this_program.display()),
        ["read"] => {
            let mut line = String::new();
            let size = std::io::stdin().read_line(&mut line).unwrap();
            print!("{size} bytes");
        }
        // 200 lines of output, and 200 lines of errors.
        ["lines"] => {
            for i in 0..200 {
                println!("output {i:03}");
                eprintln!("errors {i:03}");
            }
        }
        ["exit", code] => std::process::exit(code.parse().unwrap()),
        ["sleep", milliseconds] => sleep(milliseconds),
        // Without this error mode, Windows could open a message about the crash.
        ["crash"] => unsafe {
            SetErrorMode(0);
            std::ptr::null_mut::<i32>().write_volatile(1);
        },
        // Keeps a file open that nobody else can open or delete meanwhile.
        ["hold", file, milliseconds] => {
            let _file = std::fs::OpenOptions::new().create(true).write(true).share_mode(0).open(file).unwrap();
            sleep(milliseconds);
        }
        // Starts several programs that each hold a file, and ends without waiting for them.
        ["children", folder, count, milliseconds] => {
            for i in 0..count.parse().unwrap() {
                Command::new(&this_program).args(["hold", &format!("{folder}\\{i}"), milliseconds]).spawn().unwrap();
            }
        }
        _ => {
            print!("{}:", arguments.len());
            for argument in arguments {
                print!("[{argument}]");
            }
        }
    }
}
