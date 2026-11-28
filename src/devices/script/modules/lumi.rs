//! `lumi::*`: Xiaomi / Aqara helpers.

use rhai::{Array, Dynamic, FuncRegistration, Module};
use serde_json::Value as Json;

use crate::devices::script::convert::to_dyn;
use crate::protocol::zcl;

pub(in crate::devices::script) fn lumi_module() -> Module {
    let mut m = Module::new();
    m.set_var("MANUFACTURER_CODE", 0x115f_i64);
    FuncRegistration::new("parse_struct").set_into_module(&mut m, |data: Array| -> Dynamic {
        let bytes: Vec<u8> = data
            .iter()
            .filter_map(|b| b.as_int().ok().and_then(|b| u8::try_from(b).ok()))
            .collect();
        to_dyn(&Json::Object(zcl::parse_lumi_struct(&bytes)))
    });
    m
}
