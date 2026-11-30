// GS SKHMP30-I1 — Smart socket
// Port of the zigbee-herdsman-converters definition (src/devices/gs.ts, "SKHMP30-I1").

device(#{
    zigbee_model: ["SKHMP30-I1"],
    model: "SKHMP30-I1",
    vendor: "GS",
    description: "Smart socket",

    extend: [
        on_off(#{ power_on_behavior: false }),
        electricity_meter(),
        identify(),
    ],
});
