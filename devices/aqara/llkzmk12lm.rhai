// Aqara LLKZMK12LM — Dual relay module T2
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.acn047").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.switch.acn047"],
    model: "LLKZMK12LM",
    vendor: "Aqara",
    description: "Dual relay module T2",
    ota: true,
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,
    multi_endpoint_skip: ["power", "energy"],

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::power(),
        e::current(),
        e::energy(),
        e::voltage(),
        e::device_temperature(),
    ],

    from_zigbee: [fz::on_off(), lumi::fz_specific(), lumi::fz_power()],
    to_zigbee: [tz::on_off()],

    extend: [
        lumi::switch_type(),
        lumi::power_on_behavior(#{ lookup: [["on", 0], ["previous", 1], ["off", 2], ["toggle", 3]] }),
        lumi::operation_mode(#{ description: "Decoupled mode for 1st relay", endpoint_name: "l1" }),
        lumi::operation_mode(#{ description: "Decoupled mode for 2nd relay", endpoint_name: "l2" }),
        lumi::action(#{ endpoint_names: ["l1", "l2"] }),
        binary(#{ name: "interlock", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "manuSpecificLumi", attribute: #{ id: 0x02d0, type: 0x10 }, description: "Enabling prevents both relays being on at the same time (Interlock)", manufacturer_code: lumi::MANUFACTURER_CODE }),
        enum_lookup(#{ name: "mode", lookup: [["power", 0], ["pulse", 1], ["dry", 3]], cluster: "manuSpecificLumi", attribute: #{ id: 0x0289, type: 0x20 }, description: "Work mode: Power mode, Dry mode with impulse, Dry mode", manufacturer_code: lumi::MANUFACTURER_CODE }),
        numeric(#{ name: "pulse_length", value_min: 200, value_max: 2000, unit: "ms", cluster: "manuSpecificLumi", attribute: #{ id: 0x00eb, type: 0x21 }, description: "Impulse length in Dry mode with impulse", manufacturer_code: lumi::MANUFACTURER_CODE }),
        lumi::zigbee_ota(),
    ],
});
