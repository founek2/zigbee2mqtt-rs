//! `basic.lookup(map)` whose map is a function of the device options and the device (herdsman
//! `(options, device) => options.invert_cover ? {..} : {..}`): the table of the first case that
//! holds, else the default one.

use model::database::DeviceRecord;
use serde_json::{Map, Value as Json};

use super::value_converters::LookupValue;
use crate::DeviceCondition;

/// A lookup table, in herdsman's key order.
pub type LookupTable = Vec<(String, LookupValue)>;

/// When a [`ConditionalLookup`] case applies.
#[derive(Clone, Debug, PartialEq)]
pub enum LookupCase {
    /// The device option is truthy (`options.invert_cover`).
    Option(String),
    /// The device matches (`device.manufacturerName === ".."`).
    Device(DeviceCondition),
}

/// The tables of a `basic.lookup` whose map is a function.
#[derive(Clone, Debug, PartialEq)]
pub struct ConditionalLookup {
    pub cases: Vec<(LookupCase, LookupTable)>,
    pub otherwise: LookupTable,
    /// `lookup(map, fallbackValue)`
    pub fallback: Option<Json>,
}

impl ConditionalLookup {
    /// The table for a device with these options.
    pub fn table(&self, options: &Map<String, Json>, device: &DeviceRecord) -> &LookupTable {
        let holds = |case: &LookupCase| match case {
            LookupCase::Option(name) => options.get(name).is_some_and(protocol::js::truthy),
            LookupCase::Device(condition) => condition.matches(device),
        };
        self.cases
            .iter()
            .find(|(case, _)| holds(case))
            .map_or(&self.otherwise, |(_, table)| table)
    }
}
