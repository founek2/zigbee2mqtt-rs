// Livolo TI0001-dimmer — Zigbee dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/livolo.ts, "TI0001-dimmer").

import "local";

device(#{
    zigbee_model: ["TI0001-dimmer"],
    model: "TI0001-dimmer",
    vendor: "Livolo",
    description: "Zigbee dimmer",
    from_zigbee: [local::fz_dimmer_state()],
    to_zigbee: [local::tz_socket_switch_on_off(), local::tz_dimmer_level()],
    exposes: [e::light().with_brightness()],
    endpoints: [["left", 6], ["right", 6]],
    extend: [local::poll()],
});
