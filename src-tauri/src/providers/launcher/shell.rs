//! Adapted from PixelPerch (MIT, Copyright (c) 2026 Rover1218), see NOTICE.
//! The apps Start lists, and opening things through the shell (never elevated).

use windows::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize,
};
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::UI::Shell::{
    BHID_EnumItems, IEnumShellItems, ILCreateFromPathW, ILFree, IShellItem,
    SHCreateItemFromParsingName, SHOpenFolderAndSelectItems, SIGDN, SIGDN_NORMALDISPLAY,
    SIGDN_PARENTRELATIVEPARSING, ShellExecuteW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, PCWSTR, w};

/// Runs `f` with COM started on a thread of its own.
pub fn with_com<T: Send>(f: impl FnOnce() -> T + Send) -> Option<T> {
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }
                    .ok()
                    .ok()?;
                let value = f();
                unsafe { CoUninitialize() };
                Some(value)
            })
            .join()
            .ok()
            .flatten()
    })
}

fn name_of(item: &IShellItem, kind: SIGDN) -> Option<String> {
    unsafe {
        let p = item.GetDisplayName(kind).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s.filter(|s| !s.is_empty())
    }
}

/// Every app in Windows' Applications folder as (name, id).
pub fn apps() -> windows::core::Result<Vec<(String, String)>> {
    let mut out = Vec::new();
    unsafe {
        let folder: IShellItem = SHCreateItemFromParsingName(w!("shell:AppsFolder"), None)?;
        let items: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
        loop {
            let mut next = [None];
            let mut got = 0;
            items.Next(&mut next, Some(&mut got))?;
            let Some(item) = next[0].take().filter(|_| got == 1) else {
                break;
            };
            if let (Some(name), Some(id)) = (
                name_of(&item, SIGDN_NORMALDISPLAY),
                name_of(&item, SIGDN_PARENTRELATIVEPARSING),
            ) {
                out.push((name, id));
            }
        }
    }
    Ok(out)
}

/// A file in Windows' System32 folder.
pub fn system32(file: &str) -> String {
    let mut buffer = [0u16; 260];
    let len = unsafe { GetSystemDirectoryW(Some(&mut buffer)) } as usize;
    format!("{}\\{file}", String::from_utf16_lossy(&buffer[..len]))
}

/// Opens a path or address as a double click would.
pub fn open(target: &str) -> Result<(), String> {
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(target),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    // Windows' own convention: above 32 means it worked.
    if result.0 as usize > 32 {
        Ok(())
    } else {
        Err("Windows couldn't open it".into())
    }
}

/// Opens the folder `path` is in, with it selected.
pub fn reveal(path: &str) -> Result<(), String> {
    with_com(|| unsafe {
        let list = ILCreateFromPathW(&HSTRING::from(path));
        if list.is_null() {
            return Err("not found".to_string());
        }
        let shown = SHOpenFolderAndSelectItems(list, None, 0);
        ILFree(Some(list));
        shown.map_err(|e| e.to_string())
    })
    .unwrap_or_else(|| Err("Windows couldn't open the folder".into()))
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "reads this PC's app list; prints a count only"]
    fn apps_are_listed_on_this_pc() {
        let start = std::time::Instant::now();
        let count = super::with_com(|| super::apps().map(|a| a.len()))
            .unwrap()
            .unwrap();
        println!("{count} apps in {} ms", start.elapsed().as_millis());
        assert!(count > 10);
    }
}
