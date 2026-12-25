//! Adapted from RustyFiles (MIT, Copyright (c) 2026 Özer Güzel (gelenmedya)), see NOTICE.
//! Asks Windows Search (the system index) for files by name, or by the words
//! inside them. Windows' query helper turns the typed text into SQL; only its
//! quotes are doubled here. Blocking: call off the UI thread.

use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, CLSCTX_LOCAL_SERVER, COINIT_MULTITHREADED, CoCreateInstance,
    CoInitializeEx, CoTaskMemFree, CoUninitialize,
};
use windows::Win32::System::Search::{
    CSearchManager, DBACCESSOR_ROWDATA, DBBINDING, DBMEMOWNER_CLIENTOWNED, DBPARAMIO_NOTPARAM,
    DBPART_LENGTH, DBPART_STATUS, DBPART_VALUE, DBSTATUS_S_OK, DBTYPE_WSTR, HACCESSOR, IAccessor,
    ICommandText, IDBCreateCommand, IDBCreateSession, IDBInitialize, IRowset, ISearchManager,
    ISearchQueryHelper,
};
use windows::core::{GUID, IUnknown, Interface, w};

const CLSID_COLLATOR_DSO: GUID = GUID::from_u128(0x9e175b8b_f52a_11d8_b9a5_505054503030);
const DBGUID_DEFAULT: GUID = GUID::from_u128(0xc8b521fb_5cf3_11ce_ade5_00aa0044773d);

/// Where the typed words are looked for.
#[derive(Clone, Copy)]
pub enum Within {
    Name,
    Contents,
}

/// Paths of up to `max` files matching `query`, the newest first.
pub fn search(
    query: &str,
    within: Within,
    max: usize,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<String>, String> {
    let started = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let result = sql(query, within, max).and_then(|sql| rows(&sql, max, cancelled));
    if started.is_ok() {
        unsafe { CoUninitialize() };
    }
    result.map_err(|e| e.to_string())
}

fn sql(query: &str, within: Within, max: usize) -> windows::core::Result<String> {
    unsafe {
        let manager: ISearchManager = CoCreateInstance(&CSearchManager, None, CLSCTX_LOCAL_SERVER)?;
        let helper: ISearchQueryHelper = manager.GetCatalog(w!("SystemIndex"))?.GetQueryHelper()?;
        helper.SetQuerySelectColumns(w!("System.ItemUrl"))?;
        helper.SetQueryContentProperties(match within {
            Within::Name => w!("System.FileName"),
            Within::Contents => w!("System.Search.Contents"),
        })?;
        // Files only: no mail or other stores.
        helper.SetQueryWhereRestrictions(w!("AND SCOPE='file:'"))?;
        helper.SetQuerySorting(w!("System.DateModified DESC"))?;
        helper.SetQueryMaxResults(max as i32)?;
        // The helper copies quotes into its string literals as they are.
        let query = query.replace('\'', "''");
        let sql = helper.GenerateSQLFromUserQuery(&windows::core::HSTRING::from(query))?;
        let text = sql.to_string();
        CoTaskMemFree(Some(sql.0 as *const _));
        Ok(text?)
    }
}

/// One row: the item's URL, its byte length and its status.
const URL_CHARS: usize = 1024;
#[repr(C)]
struct Row {
    url: [u16; URL_CHARS],
    len: usize,
    status: u32,
}

/// The file's real path from the index's `System.ItemUrl`
/// (`file:C:/Users/me/a.txt`, `file://server/share/a.txt`).
fn path_of_item_url(url: &str) -> Option<String> {
    let rest = url.strip_prefix("file:")?;
    let path = if let Some(local) = rest.strip_prefix("///") {
        local.replace('/', "\\")
    } else if let Some(unc) = rest.strip_prefix("//") {
        format!(r"\\{}", unc.replace('/', "\\"))
    } else {
        rest.replace('/', "\\")
    };
    (!path.is_empty()).then_some(path)
}

fn rows(sql: &str, max: usize, cancelled: &dyn Fn() -> bool) -> windows::core::Result<Vec<String>> {
    let mut found = Vec::new();
    unsafe {
        let init: IDBInitialize =
            CoCreateInstance(&CLSID_COLLATOR_DSO, None, CLSCTX_INPROC_SERVER)?;
        init.Initialize()?;
        let session: IDBCreateCommand = init
            .cast::<IDBCreateSession>()?
            .CreateSession(None, &IDBCreateCommand::IID)?
            .cast()?;
        let command: ICommandText = session.CreateCommand(None, &ICommandText::IID)?.cast()?;
        command.SetCommandText(&DBGUID_DEFAULT, &windows::core::HSTRING::from(sql))?;
        let mut unknown: Option<IUnknown> = None;
        command.Execute(None, &IRowset::IID, None, None, Some(&mut unknown))?;
        let rowset: IRowset = unknown.ok_or_else(windows::core::Error::empty)?.cast()?;
        let accessor: IAccessor = rowset.cast()?;
        let binding = DBBINDING {
            iOrdinal: 1,
            obValue: std::mem::offset_of!(Row, url),
            obLength: std::mem::offset_of!(Row, len),
            obStatus: std::mem::offset_of!(Row, status),
            dwPart: (DBPART_VALUE.0 | DBPART_LENGTH.0 | DBPART_STATUS.0) as u32,
            dwMemOwner: DBMEMOWNER_CLIENTOWNED.0 as u32,
            eParamIO: DBPARAMIO_NOTPARAM.0 as u32,
            cbMaxLen: URL_CHARS * 2,
            wType: DBTYPE_WSTR.0 as u16,
            ..Default::default()
        };
        let mut handle = HACCESSOR::default();
        accessor.CreateAccessor(
            DBACCESSOR_ROWDATA.0 as u32,
            1,
            &binding,
            size_of::<Row>(),
            &mut handle,
            None,
        )?;
        let mut row = Box::new(Row {
            url: [0; URL_CHARS],
            len: 0,
            status: 0,
        });
        const CHUNK: usize = 16;
        let mut handles = [0usize; CHUNK];
        while found.len() < max && !cancelled() {
            // The provider fills the array the first slot points to.
            let mut first: [*mut usize; CHUNK] = [std::ptr::null_mut(); CHUNK];
            first[0] = handles.as_mut_ptr();
            let mut got = 0usize;
            let status = rowset.GetNextRows(0, 0, &mut got, &mut first);
            if got == 0 {
                break;
            }
            for &h in handles.iter().take(got) {
                row.status = u32::MAX;
                if rowset
                    .GetData(h, handle, std::ptr::from_mut(&mut *row).cast())
                    .is_ok()
                    && row.status == DBSTATUS_S_OK.0 as u32
                {
                    let len = (row.len / 2).min(URL_CHARS - 1);
                    found.extend(path_of_item_url(&String::from_utf16_lossy(&row.url[..len])));
                }
            }
            let _ = rowset.ReleaseRows(
                got,
                handles.as_ptr(),
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            if status.is_err() {
                break;
            }
        }
        let _ = accessor.ReleaseAccessor(handle, None);
    }
    found.truncate(max);
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::ERROR_SERVICE_DISABLED;

    #[test]
    fn an_item_url_is_turned_into_the_real_path() {
        assert_eq!(
            path_of_item_url("file:C:/Users/x/a b.txt").as_deref(),
            Some(r"C:\Users\x\a b.txt")
        );
        assert_eq!(
            path_of_item_url("file://nas/share/x.txt").as_deref(),
            Some(r"\\nas\share\x.txt")
        );
        assert_eq!(path_of_item_url("mapi://something"), None);
    }

    #[test]
    fn a_quote_in_the_text_stays_inside_the_sql_string() {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let text = match sql("o'brien", Within::Name, 5) {
            // Windows Search is switched off, as on GitHub's machines.
            Err(e) if e.code() == ERROR_SERVICE_DISABLED.to_hresult() => return,
            text => text.unwrap(),
        };
        assert!(text.contains("o''brien"), "quote not escaped");
        assert!(text.to_lowercase().contains("system.filename"));
        let inside = sql("word", Within::Contents, 5).unwrap();
        assert!(inside.to_lowercase().contains("system.search.contents"));
    }

    #[test]
    #[ignore = "asks this PC's Windows Search index; prints counts only"]
    fn the_index_answers_on_this_pc() {
        for within in [Within::Name, Within::Contents] {
            let start = std::time::Instant::now();
            let found = search("the", within, 20, &|| false).unwrap();
            let there = found
                .iter()
                .filter(|p| std::path::Path::new(p).exists())
                .count();
            println!(
                "{} hits, {there} exist, {} ms",
                found.len(),
                start.elapsed().as_millis()
            );
        }
    }
}
