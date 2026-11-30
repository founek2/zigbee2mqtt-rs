// YSRSAI YSR-MINI-01_dimmer — Zigbee LED controller (Dimmer)
// Port of the zigbee-herdsman-converters definition (src/devices/ysrsai.ts, "YSR-MINI-01_dimmer").

device(#{
    zigbee_model: ["ZB-DL01"],
    model: "YSR-MINI-01_dimmer",
    vendor: "YSRSAI",
    description: "Zigbee LED controller (Dimmer)",

    extend: [
        tuya::light(#{ configure_reporting: true }),
    ],
});
