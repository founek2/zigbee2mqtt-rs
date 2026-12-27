// Livolo TI0001-curtain-switch — Zigbee curtain switch (can only read status, control does not work yet)
// Port of the zigbee-herdsman-converters definition (src/devices/livolo.ts, "TI0001-curtain-switch").

import "local";

device(#{
    zigbee_model: ["TI0001-curtain-switch"],
    model: "TI0001-curtain-switch",
    vendor: "Livolo",
    description: "Zigbee curtain switch (can only read status, control does not work yet)",
    from_zigbee: [local::fz_curtain_switch_state()],
    to_zigbee: [local::tz_socket_switch_on_off()],
    exposes: [e::switch_().with_endpoint("left"), e::switch_().with_endpoint("right")],
    endpoints: [["left", 6], ["right", 6]],
    extend: [local::poll()],
});
