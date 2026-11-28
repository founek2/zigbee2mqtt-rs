//! Zigbee Device Object (profile 0x0000, endpoint 0) requests and responses used for
//! interviewing, binding and removing devices.

use anyhow::{Result, bail};

use super::zcl::Reader;
use crate::types::Ieee;

pub const PROFILE: u16 = 0x0000;

pub mod cluster {
    pub const NODE_DESCRIPTOR_REQ: u16 = 0x0002;
    pub const SIMPLE_DESCRIPTOR_REQ: u16 = 0x0004;
    pub const ACTIVE_EP_REQ: u16 = 0x0005;
    pub const DEVICE_ANNOUNCE: u16 = 0x0013;
    pub const BIND_REQ: u16 = 0x0021;
    pub const MGMT_LEAVE_REQ: u16 = 0x0034;
    pub const MGMT_PERMIT_JOIN_REQ: u16 = 0x0036;
    pub const MGMT_NWK_UPDATE_REQ: u16 = 0x0038;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeDescriptor {
    /// 0 = coordinator, 1 = router, 2 = end device
    pub logical_type: u8,
    pub manufacturer_code: u16,
    pub mains_powered: bool,
}

impl NodeDescriptor {
    pub fn device_type(&self) -> &'static str {
        match self.logical_type {
            0 => "Coordinator",
            1 => "Router",
            2 => "EndDevice",
            _ => "Unknown",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimpleDescriptor {
    pub endpoint: u8,
    pub profile_id: u16,
    pub device_id: u16,
    pub input_clusters: Vec<u16>,
    pub output_clusters: Vec<u16>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceAnnounce {
    pub nwk: u16,
    pub ieee: Ieee,
    pub capabilities: u8,
}

/// Requests: every ZDO request starts with the transaction sequence number.
pub fn node_descriptor_req(seq: u8, nwk: u16) -> Vec<u8> {
    let mut v = vec![seq];
    v.extend_from_slice(&nwk.to_le_bytes());
    v
}

pub fn active_ep_req(seq: u8, nwk: u16) -> Vec<u8> {
    node_descriptor_req(seq, nwk)
}

pub fn simple_descriptor_req(seq: u8, nwk: u16, endpoint: u8) -> Vec<u8> {
    let mut v = node_descriptor_req(seq, nwk);
    v.push(endpoint);
    v
}

/// Bind `src_ieee:src_ep/cluster` to the unicast destination `dst_ieee:dst_ep`.
pub fn bind_req(
    seq: u8,
    src_ieee: Ieee,
    src_ep: u8,
    cluster: u16,
    dst_ieee: Ieee,
    dst_ep: u8,
) -> Vec<u8> {
    let mut v = vec![seq];
    v.extend_from_slice(&src_ieee.0.to_le_bytes());
    v.push(src_ep);
    v.extend_from_slice(&cluster.to_le_bytes());
    v.push(0x03); // 64-bit destination address mode
    v.extend_from_slice(&dst_ieee.0.to_le_bytes());
    v.push(dst_ep);
    v
}

pub fn mgmt_leave_req(seq: u8, ieee: Ieee, rejoin: bool) -> Vec<u8> {
    let mut v = vec![seq];
    v.extend_from_slice(&ieee.0.to_le_bytes());
    v.push(if rejoin { 0x80 } else { 0x00 });
    v
}

pub fn mgmt_permit_join_req(seq: u8, seconds: u8) -> Vec<u8> {
    vec![seq, seconds, 0x01] // TC significance
}

/// Channel change request: `[seq][channel mask u32][scan duration 0xFE][nwkUpdateId]`.
pub fn mgmt_nwk_update_req(seq: u8, channel: u8, nwk_update_id: u8) -> Vec<u8> {
    let mut v = vec![seq];
    v.extend_from_slice(&(1u32 << channel).to_le_bytes());
    v.push(0xfe);
    v.push(nwk_update_id);
    v
}

/// Splits a response into `(seq, status, rest)`.
fn header(data: &[u8]) -> Result<(u8, Reader<'_>)> {
    let mut r = Reader::new(data);
    let (Some(_seq), Some(status)) = (r.u8(), r.u8()) else {
        bail!("truncated ZDO response")
    };
    if status != 0 {
        bail!("ZDO status {status:#04x}");
    }
    Ok((status, r))
}

pub fn response_seq(data: &[u8]) -> Option<u8> {
    data.first().copied()
}

pub fn parse_node_descriptor_rsp(data: &[u8]) -> Result<NodeDescriptor> {
    let (_, mut r) = header(data)?;
    let _nwk = r.u16();
    let b0 = r
        .u8()
        .ok_or_else(|| anyhow::anyhow!("truncated node descriptor"))?;
    let _b1 = r.u8();
    let mac_capabilities = r.u8().unwrap_or_default();
    let manufacturer_code = r.u16().unwrap_or_default();
    Ok(NodeDescriptor {
        logical_type: b0 & 0x07,
        manufacturer_code,
        mains_powered: mac_capabilities & 0x04 != 0,
    })
}

pub fn parse_active_ep_rsp(data: &[u8]) -> Result<Vec<u8>> {
    let (_, mut r) = header(data)?;
    let _nwk = r.u16();
    let count = r.u8().unwrap_or_default();
    Ok(r.take(count.into()).map(<[u8]>::to_vec).unwrap_or_default())
}

pub fn parse_simple_descriptor_rsp(data: &[u8]) -> Result<SimpleDescriptor> {
    let (_, mut r) = header(data)?;
    let _nwk = r.u16();
    let _len = r.u8();
    let err = || anyhow::anyhow!("truncated simple descriptor");
    let endpoint = r.u8().ok_or_else(err)?;
    let profile_id = r.u16().ok_or_else(err)?;
    let device_id = r.u16().ok_or_else(err)?;
    let _version = r.u8();
    let list = |r: &mut Reader| -> Vec<u16> {
        let n = r.u8().unwrap_or_default();
        (0..n).filter_map(|_| r.u16()).collect()
    };
    let input_clusters = list(&mut r);
    let output_clusters = list(&mut r);
    Ok(SimpleDescriptor {
        endpoint,
        profile_id,
        device_id,
        input_clusters,
        output_clusters,
    })
}

pub fn parse_status_rsp(data: &[u8]) -> Result<()> {
    header(data).map(|_| ())
}

pub fn parse_device_announce(data: &[u8]) -> Result<DeviceAnnounce> {
    let mut r = Reader::new(data);
    let _seq = r.u8();
    let err = || anyhow::anyhow!("truncated device announce");
    let nwk = r.u16().ok_or_else(err)?;
    let ieee = Ieee(r.ieee().ok_or_else(err)?);
    let capabilities = r.u8().unwrap_or_default();
    Ok(DeviceAnnounce {
        nwk,
        ieee,
        capabilities,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_descriptor() {
        let rsp = [
            0x01, 0x00, 0x34, 0x12, 0x0e, // seq, status, nwk, length
            0x01, 0x04, 0x01, 0x02, 0x04, 0x01, // ep 1, HA profile, device 0x0402, version
            0x02, 0x00, 0x00, 0x00, 0x05, // in: genBasic, ssIasZone
            0x01, 0x03, 0x00, // out: genIdentify
        ];
        let d = parse_simple_descriptor_rsp(&rsp).unwrap();
        assert_eq!(d.endpoint, 1);
        assert_eq!(d.profile_id, 0x0104);
        assert_eq!(d.device_id, 0x0402);
        assert_eq!(d.input_clusters, vec![0x0000, 0x0500]);
        assert_eq!(d.output_clusters, vec![0x0003]);
    }

    #[test]
    fn node_descriptor_router() {
        let rsp = [
            0x01, 0x00, 0x34, 0x12, 0x01, 0x40, 0x8e, 0x5f, 0x11, 0x52, 0x80, 0x00, 0x41, 0x2c,
            0x80, 0x00, 0x00,
        ];
        let d = parse_node_descriptor_rsp(&rsp).unwrap();
        assert_eq!(d.device_type(), "Router");
        assert_eq!(d.manufacturer_code, 0x115f);
        assert!(d.mains_powered);
    }

    #[test]
    fn device_announce() {
        let data = [0x81, 0x34, 0x12, 8, 7, 6, 5, 4, 3, 2, 1, 0x80];
        let a = parse_device_announce(&data).unwrap();
        assert_eq!(a.nwk, 0x1234);
        assert_eq!(a.ieee, Ieee(0x0102030405060708));
    }

    #[test]
    fn error_status_is_reported() {
        assert!(parse_active_ep_rsp(&[0x01, 0x81, 0x00, 0x00]).is_err());
    }
}
