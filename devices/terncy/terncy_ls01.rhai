// TERNCY TERNCY-LS01 — Smart light socket
// Port of the zigbee-herdsman-converters definition (src/devices/terncy.ts, "TERNCY-LS01").

import "local";

device(#{
    zigbee_model: ["TERNCY-LS01"],
    model: "TERNCY-LS01",
    vendor: "TERNCY",
    description: "Smart light socket",
    exposes: [e::switch_(), e::action(["single"])],
    from_zigbee: [fz::on_off(), local::terncy_raw()],
    to_zigbee: [tz::on_off()],
    extend: [local::aduro_smart_cluster()],
    configure: [zcl::bind("genOnOff", #{ endpoint: 1 })],
});
