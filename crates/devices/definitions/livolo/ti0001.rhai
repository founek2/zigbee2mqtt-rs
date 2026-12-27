// Livolo TI0001 — Zigbee switch (1, 2, 3, 4 gang)
// Port of the zigbee-herdsman-converters definition (src/devices/livolo.ts, "TI0001").
// The frame a device sends after its interview names its kind: the model ID is changed to
// the matching TI0001-* model, as in herdsman, which takes effect when the device is matched again.

import "local";

device(#{
    zigbee_model: ["TI0001          "],
    model: "TI0001",
    vendor: "Livolo",
    description: "Zigbee switch (1, 2, 3, 4 gang)",
    exposes: [e::switch_().with_endpoint("left"), e::switch_().with_endpoint("right"),
              e::switch_().with_endpoint("bottom_left"), e::switch_().with_endpoint("bottom_right")],
    from_zigbee: [local::fz_switch_state(), local::fz_switch_state_raw(), local::fz_new_switch_state_4gang(),
                  local::prevent_disconnect(1, |data| local::no_data_payload(data))],
    to_zigbee: [local::tz_socket_switch_on_off()],
    endpoints: [["left", 6], ["right", 6], ["bottom_left", 6], ["bottom_right", 6]],
    extend: [local::poll()],
});
