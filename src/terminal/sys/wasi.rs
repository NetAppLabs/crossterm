//! WASI related logic for terminal manipulation.

use crate::error::Result;
use parking_lot::Mutex;
use log::debug;

type TermiosWASI = u32;
type TermCols = u16;
type TermRows = u16;

static TERMINAL_MODE_PRIOR_RAW_MODE_WASI: Mutex<Option<TermiosWASI>> = parking_lot::const_mutex(None);

static TERMINAL_COLS_WASI: Mutex<Option<TermCols>> = parking_lot::const_mutex(Some(80));
static TERMINAL_ROWS_WASI: Mutex<Option<TermRows>> = parking_lot::const_mutex(Some(24));

pub(crate) fn is_raw_mode_enabled() -> bool {
    TERMINAL_MODE_PRIOR_RAW_MODE_WASI.lock().is_some()
}

#[allow(clippy::useless_conversion)]
pub(crate) fn size() -> Result<(u16, u16)> {
    let mut cols = 80;
    let mut rows = 24;

    let mut set_cols_global = TERMINAL_COLS_WASI.lock();
    if let Some(set_cols) = set_cols_global.as_ref() {
        cols = *set_cols;
    }
    let mut set_rows_global = TERMINAL_ROWS_WASI.lock();
    if let Some(set_rows) = set_rows_global.as_ref() {
        rows = *set_rows;
    }

    Ok((cols, rows))
}

pub(crate) fn enable_raw_mode() -> Result<()> {
    debug!("enabling raw mode");
    let mut original_mode = TERMINAL_MODE_PRIOR_RAW_MODE_WASI.lock();

    if original_mode.is_some() {
        return Ok(());
    }
    let mut ios = 1;
    let original_mode_ios = ios;
    unsafe{
        term_set_raw_mode(ios);
    }
    // Keep it last - set the original mode only if we were able to switch to the raw mode
    *original_mode = Some(original_mode_ios);

    Ok(())
}

/// Reset the raw mode.
///
/// More precisely, reset the whole termios mode to what it was before the first call
/// to [enable_raw_mode]. If you don't mess with termios outside of crossterm, it's
/// effectively disabling the raw mode and doing nothing else.
pub(crate) fn disable_raw_mode() -> Result<()> {
    debug!("disabling raw mode");
    let mut original_mode = TERMINAL_MODE_PRIOR_RAW_MODE_WASI.lock();

    if let Some(original_mode_ios) = original_mode.as_ref() {
        // Keep it last - remove the original mode only if we were able to switch back
        *original_mode = None;
        let ios = 0;
        unsafe{
            term_set_raw_mode(ios);
        }
    }
    Ok(())
}

//#[link(wasm_import_module = "wasi_experimental_console")]
#[no_mangle]
extern "C" fn term_set_columns(cols: u16) -> u32 {
    let mut original_mode = TERMINAL_COLS_WASI.lock();
    *original_mode = Some(cols);
    return 0;
}

//#[link(wasm_import_module = "wasi_experimental_console")]
#[no_mangle]
extern "C" fn term_set_rows(rows: u16) -> u32 {
    let mut original_mode = TERMINAL_ROWS_WASI.lock();
    *original_mode = Some(rows);
    return 0;
}

#[cfg(target_os = "wasi")]
#[link(wasm_import_module = "wasi_experimental_console")]
extern "C" {
  fn term_set_raw_mode(mode: u32) -> u32;
}

#[cfg(target_os = "wasi")]
#[link(wasm_import_module = "wasi_experimental_console")]
extern "C" {
  fn term_get_raw_mode() -> u32;
}