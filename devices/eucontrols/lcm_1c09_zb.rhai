// EuControls LCM-1C09-ZB — 0-10V Zigbee Dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/eucontrols.ts, "LCM-1C09-ZB").

device(#{
    zigbee_model: ["LCM-1C09-ZB Light Control"],
    model: "LCM-1C09-ZB",
    vendor: "EuControls",
    description: "0-10V Zigbee Dimmer",

    extend: [
        light(),
    ],
});
