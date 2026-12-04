// PushOk Hardware POK005 — Temperature and Humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/pushok.ts, "POK005").

device(#{
    zigbee_model: ["POK005"],
    model: "POK005",
    vendor: "PushOk Hardware",
    description: "Temperature and Humidity sensor",
    ota: true,

    extend: [
        humidity(#{ reporting: false }),
        temperature(#{ reporting: false }),
        battery(#{ percentage: true, voltage: true, low_status: false, percentage_reporting: false }),
    ],
});
