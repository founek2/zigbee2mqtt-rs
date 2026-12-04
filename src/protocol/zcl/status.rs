//! ZCL status codes (zigbee-herdsman `Zcl.Status`) and the error of a request the device answered
//! with a failure status (`ZclStatusError`).

use std::fmt;

/// `Zcl.Status[code]`; `undefined` for a code herdsman doesn't name.
pub fn status_name(code: u8) -> &'static str {
    match code {
        0x00 => "SUCCESS",
        0x01 => "FAILURE",
        0x7e => "NOT_AUTHORIZED",
        0x7f => "RESERVED",
        0x80 => "MALFORMED_COMMAND",
        0x81 => "UNSUP_COMMAND",
        0x82 => "UNSUP_GENERAL_COMMAND",
        0x83 => "UNSUP_MANUF_CLUSTER_COMMAND",
        0x84 => "UNSUP_MANUF_GENERAL_COMMAND",
        0x85 => "INVALID_FIELD",
        0x86 => "UNSUPPORTED_ATTRIBUTE",
        0x87 => "INVALID_VALUE",
        0x88 => "READ_ONLY",
        0x89 => "INSUFFICIENT_SPACE",
        0x8a => "DUPLICATE_EXISTS",
        0x8b => "NOT_FOUND",
        0x8c => "UNREPORTABLE_ATTRIBUTE",
        0x8d => "INVALID_DATA_TYPE",
        0x8e => "INVALID_SELECTOR",
        0x8f => "WRITE_ONLY",
        0x90 => "INCONSISTENT_STARTUP_STATE",
        0x91 => "DEFINED_OUT_OF_BAND",
        0x92 => "RESERVED14",
        0x93 => "ACTION_DENIED",
        0x94 => "TIMEOUT",
        0x95 => "ABORT",
        0x96 => "INVALID_IMAGE",
        0x97 => "WAIT_FOR_DATA",
        0x98 => "NO_IMAGE_AVAILABLE",
        0x99 => "REQUIRE_MORE_IMAGE",
        0x9a => "NOTIFICATION_PENDING",
        0xc0 => "HARDWARE_FAILURE",
        0xc1 => "SOFTWARE_FAILURE",
        0xc2 => "RESERVED15",
        0xc3 => "UNSUPPORTED_CLUSTER",
        0xc4 => "LIMIT_REACHED",
        _ => "undefined",
    }
}

/// A request the device answered with a failure `status`: `<request> failed (Status '<NAME>')`,
/// like zigbee-herdsman's endpoint errors wrapping a `ZclStatusError`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZclStatusError {
    pub request: String,
    pub status: u8,
}

impl fmt::Display for ZclStatusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} failed (Status '{}')",
            self.request,
            status_name(self.status)
        )
    }
}

impl std::error::Error for ZclStatusError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_like_zigbee_herdsman() {
        let e = ZclStatusError {
            request: "write customSonoffSnzb02dr2".into(),
            status: 0x87,
        };
        assert_eq!(
            e.to_string(),
            "write customSonoffSnzb02dr2 failed (Status 'INVALID_VALUE')"
        );
        assert_eq!(status_name(0x86), "UNSUPPORTED_ATTRIBUTE");
        assert_eq!(status_name(0x50), "undefined");
    }
}
