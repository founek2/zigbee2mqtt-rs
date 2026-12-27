// Livolo TI0001-hygrometer — Zigbee Digital Humidity and Temperature Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/livolo.ts, "TI0001-hygrometer").

import "local";

device(#{
    zigbee_model: ["TI0001-hygrometer"],
    model: "TI0001-hygrometer",
    vendor: "Livolo",
    description: "Zigbee Digital Humidity and Temperature Sensor",
    exposes: [e::humidity(), e::temperature()],
    from_zigbee: [local::fz_hygrometer_state(),
                  local::prevent_disconnect(2, |data| local::echo_payload(8194, data))],
    extend: [local::poll()],
});
