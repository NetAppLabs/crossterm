//! WASI related logic for terminal manipulation.

use crate::error::Result;
use log::debug;
//use parking_lot::Mutex;

//type TermiosWASI = u32;
//type TermCols = u16;
//type TermRows = u16;

//static TERMINAL_MODE_PRIOR_RAW_MODE_WASI: Mutex<Option<TermiosWASI>> =
//    parking_lot::const_mutex(None);

//static TERMINAL_COLS_WASI: Mutex<Option<TermCols>> = parking_lot::const_mutex(Some(80));
//static TERMINAL_ROWS_WASI: Mutex<Option<TermRows>> = parking_lot::const_mutex(Some(24));

pub(crate) fn is_raw_mode_enabled() -> bool {
    let raw_mode_int = term_get_raw_mode();
    //TERMINAL_MODE_PRIOR_RAW_MODE_WASI.lock().is_some()
    if raw_mode_int == 1 {
        return true;
    }
    return false;
}

#[allow(clippy::useless_conversion)]
pub(crate) fn size() -> Result<(u16, u16)> {
    /*let mut cols = 80;
    let mut rows = 24;

    let mut set_cols_global = TERMINAL_COLS_WASI.lock();
    if let Some(set_cols) = set_cols_global.as_ref() {
        cols = *set_cols;
    }
    let mut set_rows_global = TERMINAL_ROWS_WASI.lock();
    if let Some(set_rows) = set_rows_global.as_ref() {
        rows = *set_rows;
    }*/
    let cols = term_get_columns();
    let rows = term_get_rows();
    Ok((cols, rows))
}

pub(crate) fn enable_raw_mode() -> Result<()> {
    debug!("enabling raw mode");
    //let mut original_mode = TERMINAL_MODE_PRIOR_RAW_MODE_WASI.lock();

    //if original_mode.is_some() {
    //    return Ok(());
    //}
    let raw_flag = 1;
    term_set_raw_mode(raw_flag);
    // Keep it last - set the original mode only if we were able to switch to the raw mode
    //*original_mode = Some(original_mode_ios);

    Ok(())
}

/// Reset the raw mode.
///
/// More precisely, reset the whole termios mode to what it was before the first call
/// to [enable_raw_mode]. If you don't mess with termios outside of crossterm, it's
/// effectively disabling the raw mode and doing nothing else.
pub(crate) fn disable_raw_mode() -> Result<()> {
    debug!("disabling raw mode");
    //let mut original_mode = TERMINAL_MODE_PRIOR_RAW_MODE_WASI.lock();

    //if let Some(original_mode_ios) = original_mode.as_ref() {
        // Keep it last - remove the original mode only if we were able to switch back
        //*original_mode = None;
    let raw_flag = 0;
    term_set_raw_mode(raw_flag);
    //}
    Ok(())
}

#[no_mangle]
extern "C" fn term_set_columns(_cols: u16) -> u32 {
    //let mut original_mode = TERMINAL_COLS_WASI.lock();
    //*original_mode = Some(cols);
    //term_set_columns(cols);
    // disabled for now
    return 0;
}

#[no_mangle]
extern "C" fn term_set_rows(_rows: u16) -> u32 {
    //let mut original_mode = TERMINAL_ROWS_WASI.lock();
    //*original_mode = Some(rows);
    // disabled for now
    return 0;
}

#[no_mangle]
extern "C" fn term_reload() -> u32 {
    let cols = term_get_columns();
    let rows = term_get_rows();
    let mode = term_get_raw_mode();
    term_set_rows(rows);
    term_set_columns(cols);
    if mode == 0 {
        let _ = disable_raw_mode();
    } else if mode == 1 {
        let _ = enable_raw_mode();
    }
    return 0;
}

pub fn term_set_raw_mode(mode: u32) -> u32 {
    unsafe {
        //#[link(wasm_import_module = "wasi-experimental-console")]
        #[link(wasm_import_module = "wasi_snapshot_preview1")]
        extern "C" {
            #[cfg_attr(target_arch = "wasm32", link_name = "term_set_raw_mode")]
            #[cfg_attr(
                not(target_arch = "wasm32"),
                link_name = "wasi-experimental-console_term-set-raw-mode"
            )]
            fn wit_import(_: u32) -> u32;
        }
        let ret = wit_import(mode);
        ret as u32
    }
}
pub fn term_get_raw_mode() -> u32 {
    unsafe {
        //#[link(wasm_import_module = "wasi-experimental-console")]
        #[link(wasm_import_module = "wasi_snapshot_preview1")]
        extern "C" {
            #[cfg_attr(target_arch = "wasm32", link_name = "term_get_raw_mode")]
            #[cfg_attr(
                not(target_arch = "wasm32"),
                link_name = "wasi-experimental-console_term-get-raw-mode"
            )]
            fn wit_import() -> i32;
        }
        let ret = wit_import();
        ret as u32
    }
}


pub fn term_get_rows() -> u16 {
    unsafe {
        //#[link(wasm_import_module = "wasi-experimental-console")]
        #[link(wasm_import_module = "wasi_snapshot_preview1")]
        extern "C" {
            #[cfg_attr(target_arch = "wasm32", link_name = "term_get_rows")]
            #[cfg_attr(
                not(target_arch = "wasm32"),
                link_name = "wasi-experimental-console_term-get-rows"
            )]
            fn wit_import() -> u16;
        }
        let ret = wit_import();
        ret as u16
    }
}

pub fn term_get_columns() -> u16 {
    unsafe {
        //#[link(wasm_import_module = "wasi-experimental-console")]
        #[link(wasm_import_module = "wasi_snapshot_preview1")]
        extern "C" {
            #[cfg_attr(target_arch = "wasm32", link_name = "term_get_columns")]
            #[cfg_attr(
                not(target_arch = "wasm32"),
                link_name = "wasi-experimental-console_term-get-columns"
            )]
            fn wit_import() -> u16;
        }
        let ret = wit_import();
        ret as u16
    }
}