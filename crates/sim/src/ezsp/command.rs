//! The commands that configure the NCP and tell about it.

use zigbee_ezsp::ids::{self, frame as fid, mfg_token, value};
use zigbee_ezsp::{Command, ProtocolVersion, Response, Status};
use zigbee_primitives::Ieee;

use super::{EzspFront, INVALID_FRAME_ID};
use crate::mesh::{CoordinatorEndpoint, Mesh};

/// Manufacturing tokens have a fixed length, filled up with zeros.
fn token(text: &str, length: usize) -> Vec<u8> {
    let mut data = text.as_bytes().to_vec();
    data.resize(length, 0);
    data
}

impl EzspFront {
    pub(super) fn command(
        &mut self,
        mesh: &mut Mesh,
        v: ProtocolVersion,
        command: Command,
    ) -> Response {
        let response = self
            .network_command(mesh, v, command)
            .or_else(|command| self.key_command(mesh, v, command))
            .or_else(|command| self.setup_command(mesh, v, command))
            .or_else(|command| self.token_command(v, command));
        response.unwrap_or_else(|command| self.other_command(mesh, v, command))
    }

    fn version(&self) -> Response {
        let version = &self.stack_version;
        let nibble = |v: u8, at: u16| u16::from(v & 0xF) << at;
        Response::Version {
            protocol_version: self.protocol,
            stack_type: ids::STACK_TYPE_MESH,
            stack_version: nibble(version.major, 12)
                | nibble(version.minor, 8)
                | nibble(version.patch, 4)
                | nibble(version.special, 0),
        }
    }

    /// What the host sets up after a reset.
    fn setup_command(
        &mut self,
        mesh: &mut Mesh,
        v: ProtocolVersion,
        command: Command,
    ) -> Result<Response, Command> {
        let ok = Status::ok(v);
        let status = |frame_id: u16, status: Status| Response::Status { frame_id, status };
        Ok(match command {
            Command::Version { .. } => self.version(),
            Command::GetConfigurationValue { config_id } => Response::GetConfigurationValue {
                status: ok,
                value: if config_id == ids::config::KEY_TABLE_SIZE {
                    self.key_table_size
                } else if self.rehearsal && config_id == 0x0d {
                    // SECURITY_LEVEL on the synthetic coordinator.
                    5
                } else {
                    0
                },
            },
            Command::SetConfigurationValue { .. } => status(fid::SET_CONFIGURATION_VALUE, ok),
            Command::AddEndpoint {
                endpoint,
                profile_id,
                device_id,
                input_clusters,
                output_clusters,
                ..
            } => {
                let new = mesh.register(CoordinatorEndpoint {
                    endpoint,
                    profile_id,
                    device_id,
                    input_clusters,
                    output_clusters,
                });
                let result = if new { ok } else { Status::invalid_call(v) };
                status(fid::ADD_ENDPOINT, result)
            }
            Command::SetPolicy {
                policy_id,
                decision,
            } => {
                if policy_id == ids::policy::TRUST_CENTER {
                    Self::set_tc_policy(mesh, decision);
                }
                status(fid::SET_POLICY, ok)
            }
            Command::GetValue { value_id } => {
                let known = value_id == value::VERSION_INFO;
                Response::GetValue {
                    status: if known {
                        ok
                    } else {
                        Status::invalid_parameter(v)
                    },
                    value: if known {
                        self.stack_version.to_bytes()
                    } else {
                        Vec::new()
                    },
                }
            }
            Command::SetValue { value_id, value } => {
                if value_id == value::NWK_FRAME_COUNTER
                    && let Ok(bytes) = <[u8; 4]>::try_from(value.as_slice())
                {
                    self.pending_frame_counter = Some(u32::from_le_bytes(bytes));
                }
                status(fid::SET_VALUE, ok)
            }
            Command::SetManufacturerCode { .. } => Response::Empty {
                frame_id: fid::SET_MANUFACTURER_CODE,
            },
            Command::SetConcentrator { .. } => status(fid::SET_CONCENTRATOR, ok),
            Command::SetSourceRouteDiscoveryMode { .. } => Response::SetSourceRouteDiscoveryMode {
                remaining_ms: 10_000,
            },
            Command::SetRadioPower { .. } => status(fid::SET_RADIO_POWER, ok),
            other => return Err(other),
        })
    }

    fn token_command(&mut self, v: ProtocolVersion, command: Command) -> Result<Response, Command> {
        Ok(match command {
            Command::GetMfgToken { token_id } => Response::GetMfgToken {
                data: match token_id {
                    mfg_token::CUSTOM_EUI_64 => {
                        let eui = self.custom_eui.or(self.custom_eui_pending);
                        eui.map_or(vec![0xFF; 8], |e| e.to_le_bytes().to_vec())
                    }
                    mfg_token::STRING => token("zigbee-bridge sim", 32),
                    mfg_token::BOARD_NAME => token("ezsp-ncp-sim", 16),
                    _ => vec![0xFF; 2],
                },
            },
            Command::SetMfgToken { token_id, data } => {
                let frame_id = fid::SET_MFG_TOKEN;
                let mut status = Status::ok(v);
                if token_id == mfg_token::CUSTOM_EUI_64 {
                    // it can be written once
                    if self.custom_eui.is_some() || self.custom_eui_pending.is_some() {
                        status = Status::invalid_call(v);
                    } else if let Ok(bytes) = <[u8; 8]>::try_from(data.as_slice()) {
                        self.custom_eui_pending = Some(Ieee::from_le_bytes(bytes));
                    }
                }
                Response::Status { frame_id, status }
            }
            other => return Err(other),
        })
    }

    fn other_command(&mut self, mesh: &mut Mesh, v: ProtocolVersion, command: Command) -> Response {
        match command {
            Command::SendUnicast {
                destination,
                aps,
                tag,
                payload,
                ..
            } => self.send_unicast(mesh, v, destination, (aps, tag, payload)),
            Command::SendBroadcast {
                destination,
                aps,
                tag,
                payload,
                ..
            } => self.send_broadcast(mesh, v, destination, (aps, tag, payload)),
            Command::LookupEui64ByNodeId { node_id } => {
                let found = mesh.ieee_of(node_id);
                Response::LookupEui64ByNodeId {
                    status: found.map_or(Status::fail(v), |_| Status::ok(v)),
                    ieee: found.unwrap_or(Ieee::ZERO),
                }
            }
            Command::Echo { data } => Response::Echo { data },
            Command::Nop => Response::Empty { frame_id: fid::NOP },
            _ => Response::InvalidCommand {
                reason: INVALID_FRAME_ID,
            },
        }
    }
}
