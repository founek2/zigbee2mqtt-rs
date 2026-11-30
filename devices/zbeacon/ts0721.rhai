// Zbeacon TS0721 — On/off switch
// Port of the zigbee-herdsman-converters definition (src/devices/zbeacon.ts, "TS0721").

device(#{
    zigbee_model: ["TS0721"],
    model: "TS0721",
    vendor: "Zbeacon",
    description: "On/off switch",

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
