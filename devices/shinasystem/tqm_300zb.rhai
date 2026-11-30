// ShinaSystem TQM-300ZB — SiHAS Round Temperature/Humidity Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "TQM-300ZB").

device(#{
    zigbee_model: ["TQM-300Z"],
    model: "TQM-300ZB",
    vendor: "ShinaSystem",
    description: "SiHAS Round Temperature/Humidity Sensor",
    ota: true,

    extend: [
        temperature(),
        humidity(),
        battery(),
    ],
});
