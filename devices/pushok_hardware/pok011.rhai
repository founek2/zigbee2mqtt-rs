// PushOk Hardware POK011 — Illuminance sensor
// Port of the zigbee-herdsman-converters definition (src/devices/pushok.ts, "POK011").

device(#{
    zigbee_model: ["POK011"],
    model: "POK011",
    vendor: "PushOk Hardware",
    description: "Illuminance sensor",
    ota: true,

    extend: [
        illuminance(#{ reporting: false }),
        battery(#{ percentage: true, voltage: true, low_status: false, percentage_reporting: false }),
    ],
});
