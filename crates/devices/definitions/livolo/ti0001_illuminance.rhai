// Livolo TI0001-illuminance — Zigbee digital illuminance and sound sensor
// Port of the zigbee-herdsman-converters definition (src/devices/livolo.ts, "TI0001-illuminance").

import "local";

device(#{
    zigbee_model: ["TI0001-illuminance"],
    model: "TI0001-illuminance",
    vendor: "Livolo",
    description: "Zigbee digital illuminance and sound sensor",
    exposes: [
        e::binary("noise_detected", access::STATE, true, false).with_description("Indicates whether the device detected noise"),
        e::illuminance(),
        e::enum_("noise_level", access::STATE, ["silent", "normal", "lively", "noisy"]).with_description("Detected noise level"),
    ],
    from_zigbee: [local::fz_illuminance_state(),
                  // herdsman's payload reads `data.data[3]` of the Buffer, which throws
                  local::prevent_disconnect(2, |data| throw "Cannot read properties of undefined (reading '3')")],
    extend: [local::poll()],
});
