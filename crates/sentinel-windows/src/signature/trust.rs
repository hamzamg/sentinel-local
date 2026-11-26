//! WinTrust state ownership and publisher extraction.
//!
//! WinTrust retains pointers into `WINTRUST_DATA` and `WINTRUST_FILE_INFO`
//! until the state is closed. Both structures are boxed so their addresses stay
//! stable even when `TrustState` moves, and the path buffer is owned for the
//! same lifetime.

use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows::Win32::Foundation::{HANDLE, HWND};
use windows::Win32::Security::Cryptography::{CERT_NAME_SIMPLE_DISPLAY_TYPE, CertGetNameStringW};
use windows::Win32::Security::WinTrust::{
    WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0, WINTRUST_FILE_INFO,
    WTD_CACHE_ONLY_URL_RETRIEVAL, WTD_CHOICE_FILE, WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE,
    WTD_STATEACTION_VERIFY, WTD_UI_NONE, WTHelperGetProvCertFromChain,
    WTHelperGetProvSignerFromChain, WTHelperProvDataFromStateData, WinVerifyTrust,
};
use windows::core::{GUID, PCWSTR};

/// Owns one WinTrust verification and closes its state on drop.
pub(crate) struct TrustState {
    _wide: Vec<u16>,
    _file_info: Box<WINTRUST_FILE_INFO>,
    data: Box<WINTRUST_DATA>,
    action: Box<GUID>,
    status: i32,
}

impl TrustState {
    /// Runs WinVerifyTrust with no UI and no network retrieval.
    pub(crate) fn verify(path: &Path) -> Self {
        let wide: Vec<u16> = path
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        let mut file_info = Box::new(WINTRUST_FILE_INFO {
            cbStruct: std::mem::size_of::<WINTRUST_FILE_INFO>() as u32,
            pcwszFilePath: PCWSTR(wide.as_ptr()),
            hFile: HANDLE::default(),
            pgKnownSubject: std::ptr::null_mut(),
        });

        let mut data = Box::new(WINTRUST_DATA {
            cbStruct: std::mem::size_of::<WINTRUST_DATA>() as u32,
            dwUIChoice: WTD_UI_NONE,
            fdwRevocationChecks: WTD_REVOKE_NONE,
            dwUnionChoice: WTD_CHOICE_FILE,
            Anonymous: WINTRUST_DATA_0 {
                pFile: &mut *file_info,
            },
            dwStateAction: WTD_STATEACTION_VERIFY,
            dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL,
            ..Default::default()
        });

        let mut action = Box::new(WINTRUST_ACTION_GENERIC_VERIFY_V2);
        // SAFETY: `data` contains a valid WINTRUST_FILE_INFO pointer, and the
        // action, data and file-info allocations stay at stable addresses for
        // the lifetime of the returned guard. WinVerifyTrust receives matching
        // cbStruct values.
        let status = unsafe {
            WinVerifyTrust(
                HWND::default(),
                &mut *action,
                (&mut *data as *mut WINTRUST_DATA).cast(),
            )
        };

        Self {
            _wide: wide,
            _file_info: file_info,
            data,
            action,
            status,
        }
    }

    pub(crate) fn status(&self) -> i32 {
        self.status
    }

    /// Returns the signer name when the verification succeeded.
    pub(crate) fn publisher(&self) -> Option<String> {
        if self.status != 0 {
            return None;
        }
        publisher_from_state(self.data.hWVTStateData)
    }
}

impl Drop for TrustState {
    fn drop(&mut self) {
        self.data.dwStateAction = WTD_STATEACTION_CLOSE;
        // SAFETY: Closing uses the same stable WINTRUST_DATA pointer that was
        // passed to the verify call. WinTrust requires this close even when the
        // original verification failed.
        let _ = unsafe {
            WinVerifyTrust(
                HWND::default(),
                &mut *self.action,
                (&mut *self.data as *mut WINTRUST_DATA).cast(),
            )
        };
    }
}

/// Reads the publisher from a successful WinTrust state.
///
/// The caller must ensure `state` is the live `hWVTStateData` of a successful
/// verification and that the state has not been closed.
fn publisher_from_state(state: HANDLE) -> Option<String> {
    if state == HANDLE::default() {
        return None;
    }

    // SAFETY: `state` is a live WinTrust state by contract and remains alive
    // until TrustState::drop closes it.
    let provider = unsafe { WTHelperProvDataFromStateData(state) };
    if provider.is_null() {
        return None;
    }
    // SAFETY: `provider` is a valid CRYPT_PROVIDER_DATA pointer; index 0 is
    // within the signer chain when one exists.
    let signer = unsafe { WTHelperGetProvSignerFromChain(provider, 0, false, 0) };
    if signer.is_null() {
        return None;
    }
    // SAFETY: `signer` is non-null and owned by the provider state; index 0 is
    // the leaf certificate when present.
    let cert = unsafe { WTHelperGetProvCertFromChain(signer, 0) };
    if cert.is_null() {
        return None;
    }
    // SAFETY: `cert` is non-null and its pCert field points to a certificate
    // context owned by the same provider state.
    let context = unsafe { (*cert).pCert };
    if context.is_null() {
        return None;
    }

    // SAFETY: `context` is a valid CERT_CONTEXT; a null output buffer asks for
    // the required character count only.
    let length =
        unsafe { CertGetNameStringW(context, CERT_NAME_SIMPLE_DISPLAY_TYPE, 0, None, None) };
    if length <= 1 {
        return None;
    }

    let mut buffer = vec![0u16; length as usize];
    // SAFETY: `buffer` is writable for exactly `length` UTF-16 code units and
    // `context` remains valid for the duration of the call.
    let written = unsafe {
        CertGetNameStringW(
            context,
            CERT_NAME_SIMPLE_DISPLAY_TYPE,
            0,
            None,
            Some(&mut buffer),
        )
    };
    if written <= 1 || written as usize > buffer.len() {
        return None;
    }
    Some(String::from_utf16_lossy(&buffer[..(written - 1) as usize]))
}
