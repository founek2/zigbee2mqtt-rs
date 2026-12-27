// Livolo TI0001-switch-2gang — Zigbee Switch 2 gang
// Port of the zigbee-herdsman-converters definition (src/devices/livolo.ts, "TI0001-switch-2gang").

import "local";

device(#{
    zigbee_model: ["TI0001-switch-2gang"],
    model: "TI0001-switch-2gang",
    vendor: "Livolo",
    description: "Zigbee Switch 2 gang",
    from_zigbee: [local::fz_new_switch_state_2gang()],
    to_zigbee: [local::tz_socket_switch_on_off()],
    exposes: [e::switch_().with_endpoint("left"), e::switch_().with_endpoint("right")],
    endpoints: [["left", 6], ["right", 6]],
    extend: [local::poll()],
});
