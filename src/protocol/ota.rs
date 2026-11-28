//! genOta (cluster 0x0019) command and status ids.

pub const CLUSTER: u16 = 0x0019;

/// genOta commands
pub mod cmd {
    // client -> server (device -> coordinator)
    pub const QUERY_NEXT_IMAGE_REQUEST: u8 = 0x01;
    pub const IMAGE_BLOCK_REQUEST: u8 = 0x03;
    pub const IMAGE_PAGE_REQUEST: u8 = 0x04;
    pub const UPGRADE_END_REQUEST: u8 = 0x06;
    // server -> client
    pub const IMAGE_NOTIFY: u8 = 0x00;
    pub const QUERY_NEXT_IMAGE_RESPONSE: u8 = 0x02;
    pub const IMAGE_BLOCK_RESPONSE: u8 = 0x05;
    pub const UPGRADE_END_RESPONSE: u8 = 0x07;

    /// Requests that have a response command (no default response is sent for them).
    pub fn has_response(command: u8) -> bool {
        matches!(
            command,
            QUERY_NEXT_IMAGE_REQUEST
                | IMAGE_BLOCK_REQUEST
                | IMAGE_PAGE_REQUEST
                | UPGRADE_END_REQUEST
        )
    }
}

pub mod status {
    pub const SUCCESS: u8 = 0x00;
    pub const ABORT: u8 = 0x95;
    pub const NO_IMAGE_AVAILABLE: u8 = 0x98;
}
