// Livolo TI0001-switch — Zigbee switch 1 gang
// Port of the zigbee-herdsman-converters definition (src/devices/livolo.ts, "TI0001-switch").

import "local";

device(#{
    zigbee_model: ["TI0001-switch"],
    model: "TI0001-switch",
    vendor: "Livolo",
    description: "Zigbee switch 1 gang",
    from_zigbee: [local::fz_state(), fz::power_on_behavior()],
    to_zigbee: [local::tz_socket_switch_on_off(), tz::power_on_behavior()],
    exposes: [e::switch_()],
    endpoints: [["left", 6], ["right", 6]],
    extend: [local::poll()],
});
