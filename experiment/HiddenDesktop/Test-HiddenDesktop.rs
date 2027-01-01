// The program that Test-HiddenDesktop.ps1 starts.
// The first argument says what it does. Without a known one, it prints its arguments.

use std::ffi::c_void;
use std::os::windows::fs::OpenOptionsExt;
use std::process::Command;
use std::time::Duration;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentThreadId() -> u32;
    fn SetErrorMode(mode: u32) -> u32;
    fn GetConsoleProcessList(ids: *mut u32, count: u32) -> u32;
    fn QueryInformationJobObject(job: *mut c_void, kind: i32, info: *mut [u32; 36], size: u32, returned: *mut u32) -> i32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetThreadDesktop(thread: u32) -> *mut c_void;
    fn GetUserObjectInformationW(object: *mut c_void, kind: i32, info: *mut u16, size: u32, needed: *mut u32) -> i32;
    fn CreateWindowExW(extended_style: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, width: i32, height: i32,
        parent: *mut c_void, menu: *mut c_void, instance: *mut c_void, parameter: *mut c_void) -> *mut c_void;
    fn UpdateWindow(window: *mut c_void) -> i32;
    fn GetMessageW(message: *mut [u64; 6], window: *mut c_void, first: u32, last: u32) -> i32;
    fn DispatchMessageW(message: *const [u64; 6]) -> isize;
}

#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmFlush() -> i32;
}

const JOB_OBJECT_EXTENDED_LIMIT_INFORMATION: i32 = 9;
const UOI_NAME: i32 = 2;
const WS_OVERLAPPEDWINDOW: u32 = 0xCF0000;
const WS_VISIBLE: u32 = 0x10000000;

fn sleep(milliseconds: &str) {
    std::thread::sleep(Duration::from_millis(milliseconds.parse().unwrap()));
}

// Windows draws what's inside: the title again, or a rectangle, depending on the style.
fn open_window(title: &str, style: u32, width: i32, height: i32) {
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let none = std::ptr::null_mut();
    unsafe {
        let window = CreateWindowExW(0, wide("STATIC").as_ptr(), wide(title).as_ptr(), WS_OVERLAPPEDWINDOW | WS_VISIBLE | style,
            100, 100, width, height, none, none, none, none);
        assert!(!window.is_null());
        UpdateWindow(window);
    }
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
        // How many processes use the console of this one.
        ["console"] => print!("{}", unsafe { GetConsoleProcessList([0; 8].as_mut_ptr(), 8) }),
        // The limits of the job that this process is in.
        ["job"] => {
            let mut limits = [0; 36];
            let is_ok = unsafe {
                QueryInformationJobObject(std::ptr::null_mut(), JOB_OBJECT_EXTENDED_LIMIT_INFORMATION, &mut limits, 144, std::ptr::null_mut())
            };
            assert!(is_ok != 0);
            // The flags come after two 64-bit numbers.
            print!("{}", limits[4]);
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
        // Opens two windows and creates a file when they're ready.
        ["windows", style, file] => {
            open_window("Message", 0, 200, 100);
            open_window("Main", style.parse().unwrap(), 400, 300);
            let mut message = [0; 6];
            unsafe {
                // Each one waits until Windows has finished an image. Before that, a picture of the window can be black.
                for _ in 0..3 {
                    DwmFlush();
                }
                std::fs::write(file, "").unwrap();
                while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
                    DispatchMessageW(&message);
                }
            }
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
