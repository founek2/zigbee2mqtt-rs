// Third Reality 3RWS0218Z — Smart WaterLeak Sensor WL2
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RWS0218Z").

device(#{
    zigbee_model: ["3RWS0218Z"],
    model: "3RWS0218Z",
    vendor: "Third Reality",
    description: "Smart WaterLeak Sensor WL2",
    ota: true,

    extend: [
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1"] }),
        battery(),
    ],
});
