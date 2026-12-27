// Livolo TI0001-pir — Zigbee motion Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/livolo.ts, "TI0001-pir").

import "local";

device(#{
    zigbee_model: ["TI0001-pir"],
    model: "TI0001-pir",
    vendor: "Livolo",
    description: "Zigbee motion Sensor",
    exposes: [e::occupancy()],
    from_zigbee: [local::fz_pir_state(), local::prevent_disconnect(1, |data| local::no_data_payload(data))],
    extend: [local::poll()],
});
