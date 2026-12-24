// Candeo C-ZB-SM205-2G — Smart 2 gang switch module
// Port of the zigbee-herdsman-converters definition (src/devices/candeo.ts, "C-ZB-SM205-2G").
//
// The switch type is written to endpoint 1 and read back from endpoint 11, as in herdsman.

import "local";

device(#{
    fingerprint: [
        #{ model_id: "C-ZB-SM205-2G", manufacturer_name: "Candeo" },
    ],
    model: "C-ZB-SM205-2G",
    vendor: "Candeo",
    description: "Smart 2 gang switch module",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["e11", 11]], multi_endpoint_skip: ["power", "current", "voltage", "energy"] }),
        on_off(#{ endpoint_names: ["l1", "l2"] }),
        electricity_meter(#{ power: #{ min: 10, max: 600, change: 50 }, voltage: #{ min: 10, max: 600, change: 500 }, current: #{ min: 10, max: 600, change: 500 }, energy: #{ min: 10, max: 1800, change: 360000 } }),
    ],
    from_zigbee: [local::fz_switch_type()],
    to_zigbee: [local::tz_switch_type()],
    exposes: [local::switch_type_expose(()).with_endpoint("e11")],
    configure: [
        zcl::write("genOnOff", 16387, "enum8", 0xff, #{ endpoint: 1 }),
        zcl::read("genOnOff", [16387], #{ endpoint: 1 }),
        zcl::write("genOnOff", 16387, "enum8", 0xff, #{ endpoint: 2 }),
        zcl::read("genOnOff", [16387], #{ endpoint: 2 }),
    ] + local::configure_switch_type("toggle", 1, 11),
});
