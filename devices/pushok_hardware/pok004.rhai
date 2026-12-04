// PushOk Hardware POK004 — Solar powered zigbee router and illuminance sensor
// Port of the zigbee-herdsman-converters definition (src/devices/pushok.ts, "POK004").

device(#{
    zigbee_model: ["POK004"],
    model: "POK004",
    vendor: "PushOk Hardware",
    description: "Solar powered zigbee router and illuminance sensor",
    ota: true,

    extend: [
        illuminance(#{ reporting: false }),
        battery(#{ percentage: true, voltage: true, low_status: false, percentage_reporting: false }),
    ],
});
