// Livolo TI0001-socket — Zigbee socket
// Port of the zigbee-herdsman-converters definition (src/devices/livolo.ts, "TI0001-socket").

import "local";

device(#{
    zigbee_model: ["TI0001-socket"],
    model: "TI0001-socket",
    vendor: "Livolo",
    description: "Zigbee socket",
    exposes: [e::switch_()],
    from_zigbee: [local::fz_state(), fz::power_on_behavior()],
    to_zigbee: [local::tz_socket_switch_on_off(), tz::power_on_behavior()],
    extend: [local::poll()],
});
