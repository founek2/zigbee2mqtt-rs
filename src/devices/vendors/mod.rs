//! Vendor specific converters and extends (herdsman-converters `lib/<vendor>.ts`).

pub mod develco;
pub mod gledopto;
pub mod ikea;
pub mod ledvance;
pub mod legrand;
pub mod lumi;
pub mod muller_licht;
pub mod philips;
pub mod shelly;
pub mod sonoff;
pub mod sunricher;
pub mod tuya;

use crate::devices::{CustomAttribute, CustomCluster, Extend};

/// `m.deviceAddCustomCluster(name, {ID, attributes})` of a vendor whose attributes all carry
/// `manufacturer_code` (the cluster's `manufacturerCode` or each attribute's own):
/// `(id, name, data type)` per attribute.
fn custom_cluster(
    id: u16,
    name: &str,
    manufacturer_code: u16,
    attributes: &[(u16, &str, u8)],
) -> Extend {
    Extend {
        custom_clusters: vec![CustomCluster {
            id,
            name: name.into(),
            attributes: attributes
                .iter()
                .map(|&(id, name, data_type)| CustomAttribute {
                    id,
                    name: name.into(),
                    data_type,
                    manufacturer_code: Some(manufacturer_code),
                })
                .collect(),
        }],
        ..Default::default()
    }
}
