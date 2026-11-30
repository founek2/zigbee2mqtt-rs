// Chacon ZB-PM-01 — On/Off lighting module
// Port of the zigbee-herdsman-converters definition (src/devices/chacon.ts, "ZB-PM-01").

device(#{
    zigbee_model: ["ZB-PM-01"],
    model: "ZB-PM-01",
    vendor: "Chacon",
    description: "On/Off lighting module",

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
