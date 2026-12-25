//! Fork: the names of the desktop's icons and of the files in open Explorer
//! windows, exact, from UI Automation. The OCR misreads small labels over a
//! wallpaper and can't join a name that wraps onto two lines.

use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, TreeScope_Descendants, UIA_BoundingRectanglePropertyId,
    UIA_ControlTypePropertyId, UIA_IsOffscreenPropertyId, UIA_ListItemControlTypeId,
    UIA_NamePropertyId,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, EnumWindows, GA_ROOT, GetAncestor, GetClassNameW, IsIconic, IsWindowVisible,
    WindowFromPoint,
};
use windows::core::BOOL;

use super::text::{Line, Rect, Word};

/// The desktop (either of the two) and Explorer's folder windows.
const WINDOWS: &[&str] = &["Progman", "WorkerW", "CabinetWClass"];
/// The list of files inside them: Explorer's own window doesn't lead to its items.
const LISTS: &[&str] = &["SysListView32", "DirectUIHWND"];

struct Search {
    classes: &'static [&'static str],
    found: Vec<HWND>,
}

unsafe extern "system" fn each(hwnd: HWND, data: LPARAM) -> BOOL {
    unsafe {
        let search = &mut *(data.0 as *mut Search);
        let mut class = [0u16; 64];
        let len = GetClassNameW(hwnd, &mut class) as usize;
        let class = String::from_utf16_lossy(&class[..len]);
        if search.classes.contains(&class.as_str())
            && IsWindowVisible(hwnd).as_bool()
            && !IsIconic(hwnd).as_bool()
        {
            search.found.push(hwnd);
        }
    }
    true.into()
}

/// Visible top-level windows of these classes, or those inside `parent`.
fn windows_of(classes: &'static [&'static str], parent: Option<HWND>) -> Vec<HWND> {
    let mut search = Search {
        classes,
        found: Vec::new(),
    };
    let data = LPARAM(&raw mut search as isize);
    unsafe {
        match parent {
            Some(parent) => {
                let _ = EnumChildWindows(Some(parent), Some(each), data);
            }
            None => {
                let _ = EnumWindows(Some(each), data);
            }
        }
    }
    search.found
}

/// Every name that can be seen right now; empty when Windows gives none.
pub fn read(monitors: &[RECT]) -> Vec<Line> {
    let items = unsafe { items() }.unwrap_or_else(|e| {
        log::warn!("find: file names: {e}");
        Vec::new()
    });
    items
        .into_iter()
        .filter_map(|(window, name, r)| {
            let center = POINT {
                x: (r.left + r.right) / 2,
                y: (r.top + r.bottom) / 2,
            };
            let monitor = monitors.iter().position(|m| {
                (m.left..m.right).contains(&center.x) && (m.top..m.bottom).contains(&center.y)
            })?;
            // Behind another window: not on screen.
            let seen = unsafe { GetAncestor(WindowFromPoint(center), GA_ROOT) } == window;
            seen.then(|| Line {
                words: vec![Word {
                    text: name,
                    rect: Rect {
                        x: r.left as f64,
                        y: r.top as f64,
                        w: (r.right - r.left) as f64,
                        h: (r.bottom - r.top) as f64,
                    },
                }],
                monitor,
                item: true,
            })
        })
        .collect()
}

/// Each item with a name: its window, the name and where it is.
unsafe fn items() -> windows::core::Result<Vec<(HWND, String, RECT)>> {
    let mut list = Vec::new();
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let uia: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
        let is_item = uia.CreatePropertyCondition(
            UIA_ControlTypePropertyId,
            &VARIANT::from(UIA_ListItemControlTypeId.0),
        )?;
        // Both come with the list, instead of one call per item and property.
        let cache = uia.CreateCacheRequest()?;
        cache.AddProperty(UIA_NamePropertyId)?;
        cache.AddProperty(UIA_BoundingRectanglePropertyId)?;
        cache.AddProperty(UIA_IsOffscreenPropertyId)?;

        for window in windows_of(WINDOWS, None) {
            for files in windows_of(LISTS, Some(window)) {
                // A window closed meanwhile leaves the others readable.
                let Ok(found) = uia
                    .ElementFromHandle(files)
                    .and_then(|w| w.FindAllBuildCache(TreeScope_Descendants, &is_item, &cache))
                else {
                    continue;
                };
                for i in 0..found.Length().unwrap_or(0) {
                    if let Ok(item) = found.GetElement(i)
                        && let Ok(name) = item.CachedName()
                        && let Ok(rect) = item.CachedBoundingRectangle()
                        && !name.is_empty()
                        && rect.right > rect.left
                        && rect.bottom > rect.top
                        // Scrolled out of its list.
                        && !item.CachedIsOffscreen().is_ok_and(|off| off.as_bool())
                    {
                        let item = (window, String::from_utf16_lossy(&name), rect);
                        // Explorer's lists are nested: both may give the same file.
                        if !list.contains(&item) {
                            list.push(item);
                        }
                    }
                }
            }
        }
    }
    Ok(list)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Needs a real desktop: `cargo test --lib real_desktop -- --ignored --nocapture`.
    /// Prints counts only.
    #[test]
    #[ignore = "reads this PC's desktop"]
    fn real_desktop() {
        let start = std::time::Instant::now();
        let seen = read(&crate::screen::monitors()).len();
        println!(
            "names on screen: {seen}, {} ms",
            start.elapsed().as_millis()
        );
        println!(
            "with those behind windows: {}",
            unsafe { items() }.unwrap().len()
        );
    }
}
