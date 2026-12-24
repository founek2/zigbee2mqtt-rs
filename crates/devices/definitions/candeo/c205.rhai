// Candeo C205 — Zigbee switch module
// Port of the zigbee-herdsman-converters definition (src/devices/candeo.ts, "C205").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "C205", manufacturer_name: "Candeo" },
    ],
    model: "C205",
    vendor: "Candeo",
    description: "Zigbee switch module",

    extend: [on_off()],
    from_zigbee: [local::fz_switch_type()],
    to_zigbee: [local::tz_switch_type()],
    exposes: [local::switch_type_expose(())],
    configure: [
        zcl::write("genOnOff", 16387, "enum8", 0xff, #{ endpoint: 1 }),
        zcl::read("genOnOff", ["startUpOnOff"], #{ endpoint: 1 }),
    ] + local::configure_switch_type("toggle", 1, 1),
});
