//! Posa la icona de Litscast a les finestres de Windows.
//!
//! El recurs d'icona ja és dins l'executable (build.rs, ordinal 1), però Rune
//! crea la finestra amb `hIcon` buit i mai no envia `WM_SETICON`. Aquest fil
//! cerca les finestres del procés i els assigna la icona gran i la petita.
//! Només les toca si encara no tenen la icona, i ho fa amb temps d'espera per
//! no bloquejar-se si la finestra no respon.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use windows_sys::Win32::Foundation::{HANDLE, HWND, LPARAM, TRUE};
use windows_sys::core::BOOL;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetSystemMetrics, GetWindowThreadProcessId, ICON_BIG, ICON_SMALL, IMAGE_ICON,
    LR_SHARED, LoadImageW, SM_CXSMICON, SM_CYSMICON, SMTO_ABORTIFHUNG, SendMessageTimeoutW,
    WM_GETICON, WM_SETICON,
};

static INSTALLED: AtomicBool = AtomicBool::new(false);

/// Comença a vigilar les finestres del procés. Es pot cridar més d'un cop.
pub fn install() {
    if INSTALLED.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::Builder::new()
        .name("window-icon".into())
        .spawn(|| loop {
            apply();
            std::thread::sleep(Duration::from_millis(600));
        })
        .ok();
}

struct Icons {
    pid: u32,
    big: HANDLE,
    small: HANDLE,
}

fn apply() {
    let hinstance = unsafe { GetModuleHandleW(std::ptr::null()) };
    if hinstance.is_null() {
        return;
    }
    // SAFETY: només es llegeixen dades del procés i de les seves finestres.
    let (big, small) = unsafe {
        let name = 1usize as *const u16; // MAKEINTRESOURCEW(1)
        let big = LoadImageW(hinstance, name, IMAGE_ICON, 0, 0, LR_SHARED);
        let cx = GetSystemMetrics(SM_CXSMICON);
        let cy = GetSystemMetrics(SM_CYSMICON);
        let small = LoadImageW(hinstance, name, IMAGE_ICON, cx, cy, LR_SHARED);
        (big, small)
    };
    if big.is_null() && small.is_null() {
        return;
    }
    let mut icons = Icons {
        pid: std::process::id(),
        big,
        small,
    };
    let icons = &mut icons as *mut Icons;
    // SAFETY: `icons` viu fins que EnumWindows torna; el fil de la icona és
    // l'únic que el modifica.
    unsafe {
        EnumWindows(Some(each), icons as isize as LPARAM);
    }
}

unsafe extern "system" fn each(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let icons = lparam as *const Icons;
    if icons.is_null() {
        return TRUE;
    }
    // SAFETY: `lparam` apunta a `Icons` durant tota la crida d'EnumWindows.
    let icons = unsafe { &*icons };
    let mut owner = 0u32;
    unsafe {
        GetWindowThreadProcessId(hwnd, &mut owner);
    }
    if owner == icons.pid {
        unsafe {
            set(hwnd, icons);
        }
    }
    TRUE
}

/// Consulta la icona actual d'una finestra amb temps límit. `None` si no
/// respon o no en té.
unsafe fn current(hwnd: HWND, which: usize) -> Option<isize> {
    let mut result = 0usize;
    let ok = unsafe {
        SendMessageTimeoutW(
            hwnd,
            WM_GETICON,
            which,
            0,
            SMTO_ABORTIFHUNG,
            100,
            &mut result,
        )
    };
    (ok != 0 && result != 0).then_some(result as isize)
}

unsafe fn set(hwnd: HWND, icons: &Icons) {
    // SAFETY: només s'envien missatges amb temps límit a finestres del procés.
    unsafe {
        for (which, icon) in [
            (ICON_BIG as usize, icons.big),
            (ICON_SMALL as usize, icons.small),
        ] {
            if icon.is_null() {
                continue;
            }
            let wanted = icon as isize;
            if current(hwnd, which) == Some(wanted) {
                continue;
            }
            let mut result = 0usize;
            SendMessageTimeoutW(
                hwnd,
                WM_SETICON,
                which,
                wanted,
                SMTO_ABORTIFHUNG,
                100,
                &mut result,
            );
        }
    }
}
