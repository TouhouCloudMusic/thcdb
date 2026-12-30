use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::ptr::NonNull;
use std::sync::Mutex;

use infra_error::{ContextError, ResultExt};
use unicode_normalization::UnicodeNormalization;

unsafe extern "C" {
    fn opencc_open(config: *const c_char) -> *mut c_void;
    fn opencc_close(converter: *mut c_void) -> c_int;
    fn opencc_convert_utf8(
        converter: *mut c_void,
        input: *const c_char,
        len: usize,
    ) -> *mut c_char;
    fn opencc_convert_utf8_free(output: *mut c_char);
    fn opencc_error() -> *const c_char;
}

// OpenCC 1.4.2 stores the last error in a process-wide C++ string.
// Call only while holding the converter lock, which also protects the error text.
fn opencc_error_message() -> String {
    // SAFETY: OpenCC returns a NUL-terminated string valid until another OpenCC
    // call writes to it. The converter lock is held until the copy is complete.
    unsafe { CStr::from_ptr(opencc_error()) }
        .to_string_lossy()
        .into_owned()
}

struct Converter(NonNull<c_void>);

// SAFETY: OpenCC owns the converter and its dictionaries, which have no thread
// affinity. The mutex serializes all use of the handle and the C error state.
unsafe impl Send for Converter {}

impl Converter {
    fn open() -> Result<Self, ContextError> {
        let config = CString::new(env!("OPENCC_T2S_CONFIG"))
            .expect("OpenCC config has no NUL byte");
        // SAFETY: The configuration path is a valid C string for this call.
        let converter = unsafe { opencc_open(config.as_ptr()) };
        match NonNull::new(converter) {
            Some(converter) if converter.as_ptr().addr() != usize::MAX => {
                Ok(Self(converter))
            }
            _ => Err(ContextError::new(
                "load OpenCC t2s configuration",
                opencc_error_message(),
            )),
        }
    }

    fn convert(&mut self, input: &CStr) -> Result<String, ContextError> {
        // SAFETY: The descriptor and C string are live, with len readable bytes.
        let output = unsafe {
            opencc_convert_utf8(
                self.0.as_ptr(),
                input.as_ptr(),
                input.to_bytes().len(),
            )
        };
        if output.is_null() {
            return Err(ContextError::new(
                "convert text with OpenCC t2s",
                opencc_error_message(),
            ));
        }

        // SAFETY: OpenCC returns an allocated NUL-terminated C string on success.
        // Copy its contents before releasing it with the matching OpenCC API.
        unsafe {
            let converted = CStr::from_ptr(output).to_str().map(str::to_owned);
            opencc_convert_utf8_free(output);
            converted.context("decode OpenCC output as UTF-8")
        }
    }
}

impl Drop for Converter {
    fn drop(&mut self) {
        // SAFETY: This descriptor was successfully opened and is uniquely owned.
        unsafe { opencc_close(self.0.as_ptr()) };
    }
}

static CONVERTER: Mutex<Option<Converter>> = Mutex::new(None);

/// Applies NFKC, converts hiragana to katakana and converts traditional Chinese with `OpenCC t2s`.
pub fn normalize(value: &str) -> Result<String, ContextError> {
    let value: String = value
        .nfkc()
        .map(|character| match character {
            '\u{3041}'..='\u{3096}' | '\u{309D}'..='\u{309E}' => {
                char::from_u32(u32::from(character) + 0x60).unwrap_or(character)
            }
            _ => character,
        })
        .collect();
    let value = CString::new(value).context("encode search text for OpenCC")?;

    let mut guard = CONVERTER.lock().expect("OpenCC converter lock poisoned");
    let converter = match &mut *guard {
        Some(converter) => converter,
        None => guard.insert(Converter::open()?),
    };
    let normalized = converter.convert(&value);
    drop(guard);
    normalized
}

#[cfg(test)]
mod tests {
    use infra_error::ContextError;

    use super::normalize;

    #[test]
    fn normalizes_a_name_with_chinese_and_japanese_writing_variants()
    -> Result<(), ContextError> {
        assert_eq!(
            normalize("ｶﾀｶﾅ・りんご ゝゞ ＬＩＶＥ 白髮夜話")?,
            "カタカナ・リンゴ ヽヾ LIVE 白发夜话",
        );
        Ok(())
    }
}
