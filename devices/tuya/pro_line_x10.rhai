// Tervix Pro Line X10 — Underfloor heating controller - 8 zones
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "Pro Line X10").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_rfpyqax9" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_rfpyqax9" },
    ],
    model: "Pro Line X10",
    vendor: "Tervix",
    description: "Underfloor heating controller - 8 zones",

    exposes: [
        e::binary("power", access::STATE_SET, "ON", "OFF").with_description("Main power, OFF switches all zones off"),
        e::enum_("system_mode", access::STATE_SET, ["heat", "cool"]).with_description("Heating or cooling mode"),
        e::binary("zone_1", access::STATE_SET, "ON", "OFF").with_description("Zone 1 actuator"),
        e::binary("zone_2", access::STATE_SET, "ON", "OFF").with_description("Zone 2 actuator"),
        e::binary("zone_3", access::STATE_SET, "ON", "OFF").with_description("Zone 3 actuator"),
        e::binary("zone_4", access::STATE_SET, "ON", "OFF").with_description("Zone 4 actuator"),
        e::binary("zone_5", access::STATE_SET, "ON", "OFF").with_description("Zone 5 actuator"),
        e::binary("zone_6", access::STATE_SET, "ON", "OFF").with_description("Zone 6 actuator"),
        e::binary("zone_7", access::STATE_SET, "ON", "OFF").with_description("Zone 7 actuator"),
        e::binary("zone_8", access::STATE_SET, "ON", "OFF").with_description("Zone 8 actuator"),
        e::binary("pump", access::STATE, "ON", "OFF").with_description("Pump output, switches on 60 s after a zone demands"),
        e::binary("boiler", access::STATE, "ON", "OFF").with_description("Boiler dry contact, only active in heat mode"),
    ],

    extend: [
        tuya::base(#{ query_on_configure: true, query_on_device_announce: true }),
        tuya::datapoints([
            [33, "power", "onOff"],
            [101, "zone_1", "onOff"],
            [102, "zone_2", "onOff"],
            [103, "zone_3", "onOff"],
            [104, "zone_4", "onOff"],
            [105, "zone_5", "onOff"],
            [106, "zone_6", "onOff"],
            [107, "zone_7", "onOff"],
            [108, "zone_8", "onOff"],
            [109, "pump", #{ from: |v, meta| if js_number(v) == 1.0 { "ON" } else { "OFF" } }],
            [110, "boiler", #{ from: |v, meta| if js_number(v) == 1.0 { "ON" } else { "OFF" } }],
            [111, "system_mode", #{ from: |v, meta| if js_number(v) == 1.0 { "heat" } else { "cool" }, to: |v, meta| tuya::enum_(if v == "heat" { 1 } else { 0 }) }],
        ]),
    ],
});
