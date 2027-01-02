//! ENTRY-027: the reader of an Assaytrum ID, with any bytes as the value of
//! the header field. The macro takes its input in the syntax of a closure, the
//! one exception to the style of QLT-006, as in assaytrum.

#![no_main]

use assaytrum_milter::entry::AssaytrumId;

libfuzzer_sys::fuzz_target!(|value: &[u8]| {
    if let Some(id) = AssaytrumId::from_field_value(value) {
        let text = str::from_utf8(value).unwrap();
        assert_eq!(id.text(), text.trim_matches([' ', '\t', '\r', '\n']));
    }
});
