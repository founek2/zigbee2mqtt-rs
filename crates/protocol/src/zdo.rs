//! Zigbee Device Object (profile 0x0000, endpoint 0) requests and responses used for
//! interviewing, binding and removing devices.

use anyhow::{Result, bail};

use super::zcl::Reader;
use crate::types::{DeviceType, Ieee};

pub const PROFILE: u16 = 0x0000;

pub mod cluster {
    pub const NODE_DESCRIPTOR_REQ: u16 = 0x0002;
    pub const SIMPLE_DESCRIPTOR_REQ: u16 = 0x0004;
    pub const ACTIVE_EP_REQ: u16 = 0x0005;
    pub const DEVICE_ANNOUNCE: u16 = 0x0013;
    pub const BIND_REQ: u16 = 0x0021;
    pub const UNBIND_REQ: u16 = 0x0022;
    pub const CLEAR_ALL_BINDINGS_REQ: u16 = 0x002b;
    pub const MGMT_LQI_REQ: u16 = 0x0031;
    pub const MGMT_RTG_REQ: u16 = 0x0032;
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
    pub fn device_type(&self) -> DeviceType {
        DeviceType::from_logical_type(self.logical_type)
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

/// Clear_All_Bindings_req (Zigbee R23): removes the bindings to the given destinations
/// (`0xffffffffffffffff` = all), as TLV 0 `[count][eui64...]` like zigbee-herdsman.
pub fn clear_all_bindings_req(seq: u8, eui64s: &[Ieee]) -> Vec<u8> {
    let count = u8::try_from(eui64s.len().min(31)).expect("clamped");
    // TLV length is the value length minus one: 1 + 8 * count - 1
    let mut v = vec![seq, 0x00, count * 8, count];
    for e in eui64s.iter().take(count.into()) {
        v.extend_from_slice(&e.0.to_le_bytes());
    }
    v
}

/// Mgmt_Lqi_req / Mgmt_Rtg_req: `[seq][start index]`.
pub fn mgmt_table_req(seq: u8, start_index: u8) -> Vec<u8> {
    vec![seq, start_index]
}

/// An entry of a neighbor table (Mgmt_Lqi_rsp).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Neighbor {
    pub ext_pan_id: u64,
    pub ieee: Ieee,
    pub nwk: u16,
    /// 0 = coordinator, 1 = router, 2 = end device, 3 = unknown
    pub device_type: u8,
    pub rx_on_when_idle: u8,
    /// 0 = parent, 1 = child, 2 = sibling, 3 = none, 4 = previous child
    pub relationship: u8,
    pub permit_joining: u8,
    pub depth: u8,
    pub lqi: u8,
}

/// An entry of a routing table (Mgmt_Rtg_rsp).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pub destination: u16,
    /// 0 = active, 1 = discovery underway, 2 = discovery failed, 3 = inactive, 4 = validation underway
    pub status: u8,
    pub next_hop: u16,
}

impl Route {
    /// zigbee-herdsman's status names.
    pub fn status_name(&self) -> &'static str {
        match self.status {
            0 => "ACTIVE",
            1 => "DISCOVERY_UNDERWAY",
            2 => "DISCOVERY_FAILED",
            3 => "INACTIVE",
            4 => "VALIDATION_UNDERWAY",
            _ => "RESERVED",
        }
    }
}

/// A page of a management table: `(total entries, entries of this page)`.
pub type TablePage<T> = (u8, Vec<T>);

/// Mgmt_Lqi_rsp: `[seq][status][total][start][count][entry; 22 bytes]...`.
pub fn parse_lqi_rsp(data: &[u8]) -> Result<TablePage<Neighbor>> {
    let (_, mut r) = header(data)?;
    let err = || anyhow::anyhow!("truncated LQI response");
    let total = r.u8().ok_or_else(err)?;
    let _start = r.u8().ok_or_else(err)?;
    let count = r.u8().ok_or_else(err)?;
    let mut entries = vec![];
    for _ in 0..count {
        let ext_pan_id = r.ieee().ok_or_else(err)?;
        let ieee = Ieee(r.ieee().ok_or_else(err)?);
        let nwk = r.u16().ok_or_else(err)?;
        let flags = r.u8().ok_or_else(err)?;
        let permit = r.u8().ok_or_else(err)?;
        let depth = r.u8().ok_or_else(err)?;
        let lqi = r.u8().ok_or_else(err)?;
        entries.push(Neighbor {
            ext_pan_id,
            ieee,
            nwk,
            device_type: flags & 0x03,
            rx_on_when_idle: (flags >> 2) & 0x03,
            relationship: (flags >> 4) & 0x07,
            permit_joining: permit & 0x03,
            depth,
            lqi,
        });
    }
    Ok((total, entries))
}

/// Mgmt_Rtg_rsp: `[seq][status][total][start][count][entry; 5 bytes]...`.
pub fn parse_rtg_rsp(data: &[u8]) -> Result<TablePage<Route>> {
    let (_, mut r) = header(data)?;
    let err = || anyhow::anyhow!("truncated routing table response");
    let total = r.u8().ok_or_else(err)?;
    let _start = r.u8().ok_or_else(err)?;
    let count = r.u8().ok_or_else(err)?;
    let mut entries = vec![];
    for _ in 0..count {
        let destination = r.u16().ok_or_else(err)?;
        let flags = r.u8().ok_or_else(err)?;
        let next_hop = r.u16().ok_or_else(err)?;
        entries.push(Route {
            destination,
            status: flags & 0x07,
            next_hop,
        });
    }
    Ok((total, entries))
}

/// Bind `src_ieee:src_ep/cluster` to a group (16-bit group address mode).
pub fn bind_req_group(seq: u8, src_ieee: Ieee, src_ep: u8, cluster: u16, group: u16) -> Vec<u8> {
    let mut v = vec![seq];
    v.extend_from_slice(&src_ieee.0.to_le_bytes());
    v.push(src_ep);
    v.extend_from_slice(&cluster.to_le_bytes());
    v.push(0x01); // group address mode
    v.extend_from_slice(&group.to_le_bytes());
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
        assert_eq!(d.device_type(), DeviceType::Router);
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
    fn lqi_table() {
        let mut rsp = vec![0x05, 0x00, 0x02, 0x00, 0x01];
        rsp.extend_from_slice(&0xdddd_dddd_dddd_dddd_u64.to_le_bytes());
        rsp.extend_from_slice(&0x0102_0304_0506_0708_u64.to_le_bytes());
        rsp.extend_from_slice(&[0x34, 0x12]);
        rsp.extend_from_slice(&[0b0001_0101, 0x02, 0x01, 0xaa]);
        let (total, n) = parse_lqi_rsp(&rsp).unwrap();
        assert_eq!(total, 2);
        assert_eq!(
            n,
            vec![Neighbor {
                ext_pan_id: 0xdddd_dddd_dddd_dddd,
                ieee: Ieee(0x0102_0304_0506_0708),
                nwk: 0x1234,
                device_type: 1,
                rx_on_when_idle: 1,
                relationship: 1,
                permit_joining: 2,
                depth: 1,
                lqi: 0xaa,
            }]
        );
    }

    #[test]
    fn routing_table() {
        let rsp = [0x05, 0x00, 0x01, 0x00, 0x01, 0x34, 0x12, 0x00, 0x78, 0x56];
        let (total, r) = parse_rtg_rsp(&rsp).unwrap();
        assert_eq!(total, 1);
        assert_eq!(
            r,
            vec![Route {
                destination: 0x1234,
                status: 0,
                next_hop: 0x5678
            }]
        );
        assert_eq!(r[0].status_name(), "ACTIVE");
    }

    #[test]
    fn bind_to_group() {
        assert_eq!(
            bind_req_group(1, Ieee(0x0102_0304_0506_0708), 1, 0x0006, 0x0384),
            [1, 8, 7, 6, 5, 4, 3, 2, 1, 1, 0x06, 0x00, 0x01, 0x84, 0x03]
        );
    }

    #[test]
    fn clear_all_bindings() {
        assert_eq!(
            clear_all_bindings_req(7, &[Ieee(u64::MAX)]),
            [7, 0, 8, 1, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
        );
    }

    #[test]
    fn error_status_is_reported() {
        assert!(parse_active_ep_rsp(&[0x01, 0x81, 0x00, 0x00]).is_err());
    }
}
