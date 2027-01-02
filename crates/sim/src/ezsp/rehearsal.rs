//! Narrow synthetic EZSP 14 fixtures for a cold resume. See the 2024.6.2
//! Silicon Labs token-stack.h and zigbee-herdsman 10.0.4 EZSP methods.
//! No other token types or indexes are modelled.
use super::{EzspFront, Mesh};

impl EzspFront {
    pub(crate) fn enable_rehearsal(&mut self) {
        assert_eq!(self.protocol, 14);
        self.stack_version.build = 397;
        self.rehearsal = true;
    }

    pub(super) fn rehearsal_response(
        &self,
        mesh: &Mesh,
        id: u16,
        params: &[u8],
    ) -> Option<Vec<u8>> {
        // v14 lab extension for clients that query endpoint flags immediately after reset.
        if id == 3 && params.len() == 5 && params[0] == 0 {
            return Some(vec![45, 0, 0, 0, 2, 0, 0]);
        }
        // EZSP 14 CHECK_KEY_CONTEXT, indexed APP_LINK on the primary network.
        if id == 0x0110 {
            let code: u32 = match params {
                [4, i, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0]
                    if u16::from(*i) < self.key_table_size =>
                {
                    if self.key_table.contains_key(&u16::from(*i)) {
                        0
                    } else {
                        0x2d
                    }
                }
                _ => 0x21,
            };
            return Some(code.to_le_bytes().to_vec());
        }
        // Model only the two non-secret network records, primary network and index 0.
        if id == 0x0102 {
            let mut out = Vec::new();
            if let Some(n) = &mesh.network {
                match params {
                    [0x64, 0xee, 1, 0, 0, 0, 0, 0] => {
                        out.extend(n.pan_id.to_le_bytes());
                        out.extend([5, n.channel, 2, 1, 0, 0]);
                        out.extend(n.extended_pan_id.to_le_bytes());
                    }
                    [0x25, 0xe1, 1, 0, 0, 0, 0, 0] => {
                        out.extend(n.channel_mask.to_le_bytes());
                        out.extend([0, 0, n.nwk_update_id]);
                    }
                    _ => {}
                }
            }
            let mut reply = Vec::from(if out.is_empty() { 45u32 } else { 0 }.to_le_bytes());
            reply.extend(
                u32::try_from(out.len())
                    .expect("fixed network token length")
                    .to_le_bytes(),
            );
            reply.extend(out);
            return Some(reply);
        }
        None
    }
}
