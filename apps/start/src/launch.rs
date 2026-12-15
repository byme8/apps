use windows::Win32::Foundation::ERROR_CANCELLED;
use windows::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize,
};
use windows::Win32::UI::Shell::{
    SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW,
};
use windows::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOWNORMAL};
use windows::core::{HSTRING, PCWSTR};

use crate::item::Target;

struct Request {
    file: String,
    args: String,
    dir: Option<String>,
    show: i32,
}

pub enum Outcome {
    Opened,
    Cancelled,
    Failed(String),
}

fn outcome(result: windows::core::Result<()>) -> Outcome {
    match result {
        Ok(()) => Outcome::Opened,
        Err(e) if e.code() == ERROR_CANCELLED.to_hresult() => Outcome::Cancelled,
        Err(e) => Outcome::Failed(e.message()),
    }
}

pub fn run(target: &Target) -> flume::Receiver<Outcome> {
    let request = request(target);
    let (tx, rx) = flume::bounded(1);
    let failed = tx.clone();
    let spawned = std::thread::Builder::new()
        .name("launch".into())
        .spawn(move || tx.send(execute(&request)).ok());
    if let Err(e) = spawned {
        failed.send(Outcome::Failed(e.to_string())).ok();
    }
    rx
}

fn profile_dir() -> Option<String> {
    std::env::var("USERPROFILE").ok().filter(|d| !d.is_empty())
}

fn request(target: &Target) -> Request {
    let open = |file: &str, args: String| Request {
        file: file.into(),
        args,
        dir: None,
        show: SW_SHOWNORMAL.0,
    };
    match target {
        Target::App { path } => open(path, String::new()),
        Target::StoreApp { aumid } => open("explorer.exe", format!("shell:AppsFolder\\{aumid}")),
        Target::Url { url } => Request {
            dir: profile_dir(),
            ..open(url, String::new())
        },
        Target::Program { path, args } => Request {
            dir: std::path::Path::new(path)
                .parent()
                .filter(|d| d.is_dir())
                .map(|d| d.to_string_lossy().into_owned()),
            ..open(path, args.clone())
        },
        Target::SuiteApp { exe: Some(exe), .. } => open(exe, String::new()),
        Target::SuiteApp { dir, exe: None } => {
            let dev = std::path::Path::new(dir)
                .join("tools")
                .join("dev.ts")
                .is_file();
            let run = if dev {
                "bun tools/dev.ts run"
            } else {
                "cargo run"
            };
            open("cmd.exe", format!("/k cd /d \"{dir}\" && {run}"))
        }
        Target::Shell { line } | Target::Status { line, .. } => Request {
            file: "cmd.exe".into(),
            args: format!("/S /C \"{line}\""),
            dir: profile_dir(),
            show: SW_HIDE.0,
        },
    }
}

fn execute(request: &Request) -> Outcome {
    let file = HSTRING::from(request.file.as_str());
    let args = HSTRING::from(request.args.as_str());
    let dir = request.dir.as_deref().map(HSTRING::from);
    // SAFETY: ShellExecuteEx asks for COM on the calling thread; this thread is dedicated to the launch.
    let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: if args.is_empty() {
            PCWSTR::null()
        } else {
            PCWSTR(args.as_ptr())
        },
        lpDirectory: dir.as_ref().map_or(PCWSTR::null(), |d| PCWSTR(d.as_ptr())),
        nShow: request.show,
        ..Default::default()
    };
    // SAFETY: `info` is fully initialised and the strings it points to outlive the call.
    let result = outcome(unsafe { ShellExecuteExW(&mut info) });
    if com.is_ok() {
        // SAFETY: pairs with the successful CoInitializeEx above; no COM object outlives this point.
        unsafe { CoUninitialize() };
    }
    result
}
